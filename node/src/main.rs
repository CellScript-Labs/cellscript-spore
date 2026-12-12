//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

mod mixed;
#[path = "../../src/wire.rs"]
mod wire;
use wire::Operation;
const AMOUNT: u64 = 1000 * SHANNONS;

fn user(secp_hash: &Value) -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":secp_hash,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

#[cfg(test)]
fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Every input in this harness belongs to one secp group. Cover that group
// and all extra witnesses, preserving the native input_type on the first.
fn sign(tx: &mut Value, key: &SecretKey) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(!rpc.inputs.is_empty() && rpc.witnesses.len() >= rpc.inputs.len());
    let packed: packed::Transaction = rpc.into();
    let raw = packed.witnesses().get(0).context("first witness")?.raw_data();
    let args = if raw.is_empty() { packed::WitnessArgs::default() } else { packed::WitnessArgs::from_slice(&raw)? };
    let sealed = |bytes: &[u8]| args.clone().as_builder().lock(Some(Bytes::copy_from_slice(bytes)).pack()).build().as_bytes();
    let mut preimage = packed.calc_tx_hash().as_slice().to_vec();
    for (i, w) in packed.witnesses().into_iter().enumerate() {
        let field = if i == 0 { sealed(&[0; 65]) } else { w.raw_data() };
        preimage.extend((field.len() as u64).to_le_bytes());
        preimage.extend(field);
    }
    let message = Message::from_digest(ckb_hash(&preimage));
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(i32::from(id) as u8);
    tx["witnesses"][0] = json!(hex0x(&sealed(&sig)));
    Ok(())
}

fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            ensure!(status["transaction"]["witnesses"] == tx["witnesses"], "committed witnesses differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

fn script(s: &Value) -> Result<packed::Script> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Script>(s.clone())?.into())
}

fn spore_id(tx_hash: &str, previous_index: u64, output_index: u64) -> Result<[u8; 32]> {
    let prev: packed::OutPoint = serde_json::from_value::<ckb_jsonrpc_types::OutPoint>(out_point(tx_hash, previous_index))?.into();
    let first = packed::CellInput::new_builder().previous_output(prev).build();
    Ok(ckb_hash(&[first.as_slice(), &output_index.to_le_bytes()].concat()))
}

fn typed(lock: &Value, ty: &Value) -> Value {
    let mut cell = output(AMOUNT, lock);
    cell["type"] = ty.clone();
    cell
}

fn run(net: &mut CkbDevnet, genesis: &Value, file: &str, original: bool) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let always = always_success_dep(base["hash"].as_str().context("genesis cellbase")?);
    let secp = ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp code")?)?);
    let secp_dep =
        json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep groups")?,0),"dep_type":"dep_group"});
    let (alice_key, alice) = user(&json!(&secp))?;
    let (bob_key, bob) = user(&json!(&secp))?;
    ensure!(alice != bob);
    let code = fs::read(file)?;
    let hash = ckb_hash_hex(&code);
    let funding = net.collect_spendable((code.len() as u64 + 2000) * SHANNONS)?;
    let total = funding["total_capacity"].as_u64().context("total")?;
    let code_cap = (code.len() as u64 + 100) * SHANNONS;
    let setup = transaction(
        funding_cells(&funding),
        vec![output(code_cap, &always_success_lock("0x")), output(total - code_cap, &alice)],
        vec![hex0x(&code), "0x".into()],
        vec![always],
        vec!["0x".into(); funding_cells(&funding).len()],
        vec![],
    )?;
    let mut deploy = commit(net, &setup, "fund and deploy")?;
    let deployed = committed_transaction_hash(&deploy)?;
    let deps = vec![json!({"out_point":out_point(deployed,0),"dep_type":"code"}), secp_dep];
    let a = script(&alice)?;
    let b = script(&bob)?;
    let id = spore_id(deployed, 1, 1)?;
    let payload = wire::spore_data(b"text/plain;charset=utf-8", b"Spore on an isolated integration chain");
    let digest = ckb_hash(&payload);
    let type_for = |args: &[u8]| json!({"code_hash":hash,"hash_type":"data2","args":hex0x(args)});
    let ty = type_for(&id);
    let proof = |id: &[u8], op: Operation<'_>| -> Result<Vec<String>> {
        let selector = script(&type_for(id))?.calc_script_hash();
        Ok(vec!["0x".into(), hex0x(&wire::envelope(selector.as_slice(), &wire::action(id, op)))])
    };
    let mint = |args: &[u8], digest: &[u8]| {
        transaction(
            &[input(&deploy, 1)],
            vec![output(total - code_cap - AMOUNT, &alice), typed(&alice, &type_for(args))],
            vec!["0x".into(), hex0x(&payload)],
            deps.clone(),
            proof(args, Operation::Mint { to: a.as_slice(), digest })?,
            vec![],
        )
    };
    let type_error = |mut tx: Value, key: &SecretKey, label: &str, source: &str, exit: i64| -> Result<Value> {
        sign(&mut tx, key)?;
        net.dry_run_rejects(&tx, label, Some(source), Some(&hash), Some(exit))
    };
    let unsigned = |tx: &Value, label: &str| net.dry_run_rejects(tx, label, Some("Inputs[0].Lock"), Some(&secp), Some(-2));
    let index_error = type_error(
        mint(&spore_id(deployed, 1, 0)?, &digest)?,
        &alice_key,
        "wrong mint output index",
        "Outputs[1].Type",
        if original { 63 } else { 5 },
    )?;
    let digest_error =
        type_error(mint(&id, &[0; 32])?, &alice_key, "wrong content digest", "Outputs[1].Type", if original { 12 } else { 5 })?;
    let mut tx = mint(&id, &digest)?;
    let missing_mint = unsigned(&tx, "unsigned mint")?;
    sign(&mut tx, &alice_key)?;
    let minted = commit(net, &tx, "mint at output 1")?;
    let transfer = |data: &[u8], to: &packed::Script| {
        transaction(
            &[input(&minted, 1)],
            vec![typed(&bob, &ty)],
            vec![hex0x(data)],
            deps.clone(),
            proof(&id, Operation::Transfer { from: a.as_slice(), to: to.as_slice() })?,
            vec![],
        )
    };
    let mut changed = payload.clone();
    *changed.last_mut().unwrap() ^= 1;
    let mutation =
        type_error(transfer(&changed, &b)?, &alice_key, "changed content", "Inputs[0].Type", if original { 61 } else { 5 })?;
    let recipient_error =
        type_error(transfer(&payload, &a)?, &alice_key, "wrong recipient", "Inputs[0].Type", if original { 13 } else { 5 })?;
    let mut tx = transfer(&payload, &b)?;
    let missing_transfer = unsigned(&tx, "unsigned transfer")?;
    sign(&mut tx, &alice_key)?;
    // Change only script_info_hash in a valid Action. Re-sign to isolate the Lock check.
    let mut stale = tx.clone();
    let mut extra = decode_hex(stale["witnesses"][1].as_str().context("message")?)?;
    extra[52] ^= 1;
    stale["witnesses"][1] = json!(hex0x(&extra));
    let stale_signature = net.dry_run_rejects(&stale, "changed signed message", Some("Inputs[0].Lock"), Some(&secp), Some(-31))?;
    sign(&mut stale, &alice_key)?;
    let resigned = net.dry_run(&stale)?;
    let transferred = commit(net, &tx, "transfer to second owner")?;
    let burn = |claimed: &[u8]| -> Result<Value> {
        let body = wire::action(claimed, Operation::Burn { from: b.as_slice() });
        let envelope = wire::envelope(script(&ty)?.calc_script_hash().as_slice(), &body);
        transaction(
            &[input(&transferred, 0)],
            vec![output(AMOUNT, &bob)],
            vec!["0x".into()],
            deps.clone(),
            vec!["0x".into(), hex0x(&envelope)],
            vec![],
        )
    };
    let id_error = type_error(burn(&[0; 32])?, &bob_key, "wrong burn identifier", "Inputs[0].Type", if original { 12 } else { 38 })?;
    let mut tx = burn(&id)?;
    let missing_burn = unsigned(&tx, "unsigned burn")?;
    sign(&mut tx, &bob_key)?;
    let burned = commit(net, &tx, "burn to untyped output")?;
    deploy["tx"]["outputs_data"][0] = Value::Null;
    Ok(
        json!({"elf":file,"sha256":sha256_hex(&code),"data_hash":hash,"deployment":deploy,"minted":minted,"transferred":transferred,"burned":burned,
        "checks":{"index":index_error,"digest":digest_error,"mutation":mutation,"recipient":recipient_error,"burn_id":id_error,
        "unsigned_mint":missing_mint,"unsigned_transfer":missing_transfer,"unsigned_burn":missing_burn,"changed_witness":stale_signature,
        "resigned":resigned}}),
    )
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = Command::new(&binary).arg("--version").output()?;
    let version = String::from_utf8(version.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let file = match std::env::args().nth(1).as_deref() {
        None => "target/artifacts/native.elf",
        Some("bundle") => "target/mixed-review/receipt.elf",
        Some(arg) => bail!("unknown profile {arg}"),
    };
    let mut mixed = mixed::run(&mut net, &genesis, file)?;
    mixed["ckb"] = json!(version.trim());
    mixed["revision"] = json!(pin);
    mixed["binary_sha256"] = json!(sha256_hex(&fs::read(&binary)?));
    mixed["genesis"] = genesis["header"]["hash"].clone();
    fs::write(dir.join("mixed.json"), serde_json::to_string_pretty(&mixed)? + "\n")?;
    if file == "target/mixed-review/receipt.elf" {
        return Ok(());
    }
    let reference = run(&mut net, &genesis, "target/upstream.elf", true)?;
    let translated = run(&mut net, &genesis, "target/artifacts/spore.elf", false)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"original":reference,"cellscript":translated});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod receipts;
