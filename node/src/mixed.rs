// SPDX-License-Identifier: MIT
//! Two pre-existing tokens, two Type groups and one wallet signature.
use super::*;

fn reject(net: &CkbDevnet, checks: &mut Vec<Value>, label: &str, tx: &Value, source: &str, hash: &str, exit: i64) -> Result<()> {
    let mut check = net.dry_run_rejects(tx, label, Some(source), Some(hash), Some(exit))?;
    check["tx"] = tx.clone();
    checks.push(check);
    Ok(())
}

pub(super) fn run(net: &mut CkbDevnet, genesis: &Value, native_file: &str) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let always = always_success_dep(base["hash"].as_str().context("cellbase")?);
    let secp = ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp code")?)?);
    let wallet =
        json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep group")?,0),"dep_type":"dep_group"});
    let (alice_key, alice) = user(&json!(secp))?;
    let (bob_key, bob) = user(&json!(secp))?;
    ensure!(alice != bob);
    let a = script(&alice)?;
    let b = script(&bob)?;
    let old = fs::read("target/upstream.elf")?;
    let native = fs::read(native_file)?;
    let h0 = ckb_hash_hex(&old);
    let h1 = ckb_hash_hex(&native);
    let c0 = (old.len() as u64 + 100) * SHANNONS;
    let c1 = (native.len() as u64 + 100) * SHANNONS;
    let needed = c0 + c1 + 2 * AMOUNT;
    let funding = net.collect_spendable(needed + 100 * SHANNONS)?;
    let change = funding["total_capacity"].as_u64().context("capacity")? - needed;
    let cells = funding_cells(&funding);
    let code = always_success_lock("0x");
    let setup = transaction(
        cells,
        vec![output(c0, &code), output(c1, &code), output(AMOUNT, &alice), output(AMOUNT, &alice), output(change, &alice)],
        vec![hex0x(&old), hex0x(&native), "0x".into(), "0x".into(), "0x".into()],
        vec![always],
        vec!["0x".into(); cells.len()],
        vec![],
    )?;
    let mut deploy = commit(net, &setup, "deploy two Spore Types")?;
    let hash = committed_transaction_hash(&deploy)?;
    let dep = |i| json!({"out_point":out_point(hash,i),"dep_type":"code"});
    let id0 = spore_id(hash, 2, 0)?;
    let id1 = spore_id(hash, 3, 0)?;
    ensure!(id0 != id1);
    let ty0 = json!({"code_hash":h0,"hash_type":"data2","args":hex0x(&id0)});
    let ty1 = json!({"code_hash":h1,"hash_type":"data2","args":hex0x(&id1)});
    let data0 = wire::spore_data(b"text/plain", b"Original Spore");
    let data1 = wire::spore_data(b"text/plain", b"Native Spore");
    let digest0 = ckb_hash(&data0);
    let digest1 = ckb_hash(&data1);
    let selector0 = script(&ty0)?.calc_script_hash();
    let selector1 = script(&ty1)?.calc_script_hash();
    let envelope = |op| hex0x(&wire::envelope(selector0.as_slice(), &wire::action(&id0, op)));
    let entry = |op| -> Result<String> {
        let raw = wire::native(selector1.as_slice(), &id1, op, ckb_hash);
        let encoded = Command::new("node")
            .arg("scripts/entry.mjs")
            .args([
                hex0x(selector1.as_slice()),
                raw[40].to_string(),
                hex0x(&id1),
                hex0x(&raw[76..108]),
                hex0x(&raw[108..140]),
                hex0x(&raw[140..]),
            ])
            .output()?;
        ensure!(encoded.status.success(), "SDK: {}", String::from_utf8_lossy(&encoded.stderr));
        ensure!(encoded.stdout == raw, "SDK and Rust entry bytes differ");
        Ok(hex0x(&wire::input_type(&encoded.stdout)))
    };
    let mut checks = vec![];
    let mut tx = transaction(
        &[input(&deploy, 2)],
        vec![typed(&alice, &ty0)],
        vec![hex0x(&data0)],
        vec![dep(0), wallet.clone()],
        vec!["0x".into(), envelope(Operation::Mint { to: a.as_slice(), digest: &digest0 })],
        vec![],
    )?;
    sign(&mut tx, &alice_key)?;
    let original = commit(net, &tx, "mint original")?;
    let mut tx = transaction(
        &[input(&deploy, 3)],
        vec![typed(&alice, &ty1)],
        vec![hex0x(&data1)],
        vec![dep(1), wallet.clone()],
        vec![entry(Operation::Mint { to: a.as_slice(), digest: &digest1 })?],
        vec![],
    )?;
    let mut bad = tx.clone();
    bad["witnesses"][0] = json!(entry(Operation::Mint { to: a.as_slice(), digest: &[0; 32] })?);
    sign(&mut bad, &alice_key)?;
    reject(net, &mut checks, "wrong mint digest", &bad, "Outputs[0].Type", &h1, 5)?;
    sign(&mut tx, &alice_key)?;
    let minted = commit(net, &tx, "mint native with shared slot")?;
    let deps = vec![dep(0), dep(1), wallet];
    let op = Operation::Transfer { from: a.as_slice(), to: b.as_slice() };
    let mut tx = transaction(
        &[input(&original, 0), input(&minted, 0)],
        vec![typed(&bob, &ty0), typed(&bob, &ty1)],
        vec![hex0x(&data0), hex0x(&data1)],
        deps.clone(),
        vec!["0x".into(), entry(op)?, envelope(op)],
        vec![],
    )?;
    reject(net, &mut checks, "missing wallet signature", &tx, "Inputs[0].Lock", &secp, -2)?;
    sign(&mut tx, &alice_key)?;
    let wrong = Operation::Transfer { from: a.as_slice(), to: a.as_slice() };
    for (slot, bytes, label, source, code, exit) in [
        (1, entry(wrong)?, "wrong native recipient", "Inputs[1].Type", &h1, 5),
        (2, envelope(wrong), "wrong original recipient", "Inputs[0].Type", &h0, 13),
    ] {
        let mut bad = tx.clone();
        bad["witnesses"][slot] = json!(bytes);
        reject(net, &mut checks, &format!("stale signature slot {slot}"), &bad, "Inputs[0].Lock", &secp, -31)?;
        sign(&mut bad, &alice_key)?;
        reject(net, &mut checks, label, &bad, source, code, exit)?;
    }
    for (label, slot, bytes, source, code, exit) in [
        (
            "wrong target",
            1,
            hex0x(&wire::input_type(&wire::native(selector0.as_slice(), &id1, op, ckb_hash))),
            "Inputs[1].Type",
            &h1,
            5,
        ),
        ("wrong native sender", 1, entry(Operation::Transfer { from: b.as_slice(), to: b.as_slice() })?, "Inputs[1].Type", &h1, 5),
        ("missing original action", 2, "0x".into(), "Inputs[0].Type", &h0, 8),
    ] {
        let mut bad = tx.clone();
        bad["witnesses"][slot] = json!(bytes);
        sign(&mut bad, &alice_key)?;
        reject(net, &mut checks, label, &bad, source, code, exit)?;
    }
    let mut swapped = tx.clone();
    swapped["witnesses"].as_array_mut().unwrap().swap(1, 2);
    sign(&mut swapped, &alice_key)?;
    reject(net, &mut checks, "raw action in native slot", &swapped, "Inputs[1].Type", &h1, 25)?;
    for (index, code, exit) in [(0, &h0, 61), (1, &h1, 61)] {
        let mut bad = tx.clone();
        bad["outputs_data"][index] = tx["outputs_data"][1 - index].clone();
        sign(&mut bad, &alice_key)?;
        reject(net, &mut checks, &format!("changed content {index}"), &bad, &format!("Inputs[{index}].Type"), code, exit)?;
    }
    let transferred = commit(net, &tx, "transfer both to Bob")?;
    let op = Operation::Burn { from: b.as_slice() };
    let mut tx = transaction(
        &[input(&transferred, 0), input(&transferred, 1)],
        vec![output(2 * AMOUNT, &bob)],
        vec!["0x".into()],
        deps,
        vec!["0x".into(), entry(op)?, envelope(op)],
        vec![],
    )?;
    sign(&mut tx, &alice_key)?;
    reject(net, &mut checks, "former owner", &tx, "Inputs[0].Lock", &secp, -31)?;
    sign(&mut tx, &bob_key)?;
    let burned = commit(net, &tx, "burn both as Bob")?;
    deploy["tx"]["outputs_data"][0] = Value::Null;
    deploy["tx"]["outputs_data"][1] = Value::Null;
    Ok(json!({"deployment":deploy,"old_mint":original,"native_mint":minted,"transfer":transferred,"burn":burned,"negative":checks}))
}
