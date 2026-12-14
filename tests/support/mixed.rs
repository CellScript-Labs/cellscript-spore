// SPDX-License-Identifier: MIT
//! Replay the Spore transactions with the real standard Lock and exact signed bytes.
use super::*;
use std::{fs, path::Path};

const LIMIT: u64 = 100_000_000;
const CELLBASE: &str = "f45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";
const DEP_GROUPS: &str = "9343826020c05fa36ed85c9d1c7d160f961f72368476ae040772bf8a4cb9d3ac";

fn point(hash: &str, n: u32) -> packed::OutPoint {
    packed::OutPoint::new(packed::Byte32::from_slice(&hex::decode(hash).unwrap()).unwrap(), n)
}

fn ledger() -> Context {
    let mut ctx = Context::new_with_deterministic_rng();
    let mut group = vec![];
    // Order in the pinned integration genesis dep group.
    for (index, file) in [(3, "specs/cells/secp256k1_data"), (1, "specs/cells/secp256k1_blake160_sighash_all")] {
        let bytes = ckb_system_scripts::BUNDLED_CELL.get(file).unwrap().into_owned();
        let member = point(CELLBASE, index);
        ctx.create_cell_with_out_point(member.clone(), packed::CellOutput::default(), Bytes::from(bytes));
        group.push(member);
    }
    let data: packed::OutPointVec = group.pack();
    ctx.create_cell_with_out_point(point(DEP_GROUPS, 0), packed::CellOutput::default(), data.as_bytes());
    ctx
}

fn tx(body: &Value) -> TransactionView {
    let packed: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(body.clone()).unwrap().into();
    packed.into_view()
}

fn insert(ctx: &mut Context, receipt: &Value, transaction: &TransactionView) {
    assert_eq!(receipt["status"]["status"], "committed");
    assert_eq!(receipt["tx_hash"], format!("0x{}", hex::encode(transaction.hash().as_slice())));
    for (i, (cell, data)) in transaction.outputs_with_data_iter().enumerate() {
        let out = packed::OutPoint::new(transaction.hash(), i as u32);
        assert!(ctx.get_cell(&out).is_none());
        ctx.create_cell_with_out_point(out, cell, data);
    }
}

fn verify(ctx: &Context, transaction: &TransactionView, receipt: &Value) -> u64 {
    let cap = transaction
        .inputs()
        .into_iter()
        .map(|i| {
            let (cell, _) = ctx.get_cell(&i.previous_output()).unwrap();
            u64::from(cell.capacity())
        })
        .sum::<u64>();
    assert_eq!(cap, transaction.outputs().into_iter().map(|o| u64::from(o.capacity())).sum::<u64>());
    let cycles = ctx.verify_tx(transaction, LIMIT).unwrap();
    assert_eq!(receipt["cycles"], format!("0x{cycles:x}"));
    cycles
}

fn rejects(ctx: &Context, transaction: TransactionView, case: &Value) {
    let msg = ctx.verify_tx(&transaction, LIMIT).unwrap_err().to_string();
    let want = &case["expected"];
    for text in [msg.as_str(), case["reason"].as_str().unwrap()] {
        assert!(text.contains(want["source"].as_str().unwrap()), "{text}");
        assert!(text.contains(&want["data_hash"].as_str().unwrap()[2..]), "{text}");
        assert!(text.contains(&format!("error code {} ", want["error_code"])), "{text}");
    }
}

fn replay(r: &Value, program: &str) -> Value {
    use wire::Operation;
    assert_eq!(r["genesis"], "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5");
    assert_eq!(r["revision"], include_str!("../../node/ckb.rev").trim());
    let mut ctx = ledger();
    let elf = [fs::read("target/upstream.elf").unwrap(), fs::read(program).unwrap()];
    let mut body = r["deployment"]["tx"].clone();
    for (i, code) in elf.iter().enumerate() {
        assert!(body["outputs_data"][i].is_null());
        body["outputs_data"][i] = json!(format!("0x{}", hex::encode(code)));
    }
    let setup = tx(&body);
    insert(&mut ctx, &r["deployment"], &setup);
    let old = tx(&r["old_mint"]["tx"]);
    let native = tx(&r["native_mint"]["tx"]);
    let transfer = tx(&r["transfer"]["tx"]);
    let burn = tx(&r["burn"]["tx"]);
    let alice = setup.outputs().get(2).unwrap().lock();
    let bob = transfer.outputs().get(0).unwrap().lock();
    assert_ne!(alice, bob);
    assert_eq!(alice, setup.outputs().get(3).unwrap().lock());
    let mut types = vec![];
    let mut ids = vec![];
    let amount = 1000 * 100_000_000u64;
    for (i, mint) in [&old, &native].into_iter().enumerate() {
        assert_eq!(mint.inputs().len(), 1);
        assert_eq!(mint.outputs().len(), 1);
        let input = mint.inputs().get(0).unwrap();
        assert_eq!(input.previous_output(), packed::OutPoint::new(setup.hash(), 2 + i as u32));
        let id = cellscript::ckb_blake2b256(&[input.as_slice(), &0u64.to_le_bytes()].concat());
        let minted = mint.outputs().get(0).unwrap();
        let ty = minted.type_().to_opt().unwrap();
        assert_eq!(ty.code_hash().as_slice(), &cellscript::ckb_blake2b256(&elf[i]));
        assert_eq!(ty.args().raw_data().as_ref(), &id);
        assert_eq!(minted.lock(), alice);
        assert_eq!(u64::from(minted.capacity()), amount);
        let content: [&[u8]; 2] = [b"Original Spore", b"Native Spore"];
        assert_eq!(mint.outputs_data().get(0).unwrap().raw_data().as_ref(), wire::spore_data(b"text/plain", content[i]));
        assert_eq!(transfer.inputs().get(i).unwrap().previous_output(), packed::OutPoint::new(mint.hash(), 0));
        assert_eq!(transfer.outputs().get(i).unwrap(), minted.as_builder().lock(bob.clone()).build());
        assert_eq!(transfer.outputs_data().get(i), mint.outputs_data().get(0));
        assert_eq!(burn.inputs().get(i).unwrap().previous_output(), packed::OutPoint::new(transfer.hash(), i as u32));
        types.push(ty);
        ids.push(id);
    }
    assert_ne!(ids[0], ids[1]);
    assert_eq!((transfer.inputs().len(), transfer.outputs().len()), (2, 2));
    assert_eq!((burn.inputs().len(), burn.outputs().len()), (2, 1));
    assert!(burn.outputs_data().get(0).unwrap().raw_data().is_empty());
    assert_eq!(burn.outputs().get(0).unwrap(), packed::CellOutput::new_builder().lock(bob.clone()).capacity(2 * amount).build());
    let mut rows = vec![];
    for (name, t, who, groups) in [
        ("old_mint", &old, &alice, vec![0]),
        ("native_mint", &native, &alice, vec![1]),
        ("transfer", &transfer, &alice, vec![0, 1]),
        ("burn", &burn, &bob, vec![0, 1]),
    ] {
        let cycles = verify(&ctx, t, &r[name]);
        let wallet = cost_trace::measure(&ctx, t, who, ScriptGroupType::Lock, LIMIT).authoritative_cycles.unwrap();
        let mut total = wallet;
        let mut details = vec![];
        let first = packed::WitnessArgs::from_slice(&t.witnesses().get(0).unwrap().raw_data()).unwrap();
        let signature = first.lock().to_opt().unwrap().raw_data();
        assert_eq!(signature.len(), 65);
        let sealed = |payload: Option<Bytes>| {
            packed::WitnessArgs::new_builder().lock(Some(signature.clone()).pack()).input_type(payload.pack()).build().as_bytes()
        };
        let mut witnesses = vec![sealed(None)];
        if t.inputs().len() == 2 {
            witnesses.push(Bytes::new());
        }
        for i in groups {
            let ty = &types[i];
            let digest = cellscript::ckb_blake2b256(&t.outputs_data().get(0).unwrap().raw_data());
            let op = match name {
                "transfer" => Operation::Transfer { from: alice.as_slice(), to: bob.as_slice() },
                "burn" => Operation::Burn { from: bob.as_slice() },
                _ => Operation::Mint { to: alice.as_slice(), digest: &digest },
            };
            let target = ty.calc_script_hash();
            if i == 0 {
                witnesses.push(Bytes::from(wire::envelope(target.as_slice(), &wire::action(&ids[i], op))));
            } else {
                let payload = wire::native(target.as_slice(), &ids[i], op, cellscript::ckb_blake2b256);
                if name == "native_mint" {
                    witnesses[0] = sealed(Some(payload.into()));
                } else {
                    witnesses[1] = Bytes::from(wire::input_type(&payload));
                }
            }
            let group = observe(&ctx, t, ty, ScriptGroupType::Type, &elf[i], true);
            total += group["group_cycles"].as_u64().unwrap();
            details.push(group);
        }
        assert_eq!(witnesses, t.witnesses().into_iter().map(|w| w.raw_data()).collect::<Vec<_>>());
        assert_eq!(cycles, total);
        rows.push(json!({"stage":name,"cycles":cycles,"wallet_cycles":wallet,"groups":details,
            "witness_bytes":witnesses.iter().map(Bytes::len).collect::<Vec<_>>(),
            "signed_sha256":hex::encode(Sha256::digest(t.data().as_slice()))}));
        insert(&mut ctx, &r[name], t);
    }
    let negatives = r["negative"].as_array().unwrap();
    assert_eq!(negatives.len(), 13);
    for (i, (case, expected)) in negatives.iter().zip([5, -2, -31, 5, -31, 13, 5, 5, 8, 25, 61, 61, -31]).enumerate() {
        let invalid = tx(&case["tx"]);
        let valid = match i {
            0 => &native,
            12 => &burn,
            _ => &transfer,
        };
        assert_eq!(invalid.inputs().as_slice(), valid.inputs().as_slice());
        assert_eq!(invalid.cell_deps().as_slice(), valid.cell_deps().as_slice());
        assert_eq!(invalid.outputs().as_slice(), valid.outputs().as_slice());
        assert_ne!(invalid.data().as_slice(), valid.data().as_slice());
        assert_eq!(case["expected"]["error_code"], expected);
        rejects(&ctx, invalid, case);
    }
    json!(rows)
}

#[test]
#[ignore = "fresh local node required"]
fn fresh() {
    let dir = std::env::var("RUN_DIR").unwrap();
    let root = Path::new(&dir);
    let metrics = replay(&serde_json::from_slice(&fs::read(root.join("mixed.json")).unwrap()).unwrap(), "target/artifacts/native.elf");
    fs::write(root.join("mixed-groups.json"), serde_json::to_string_pretty(&metrics).unwrap() + "\n").unwrap();
}

#[test]
fn signed_spore() {
    let data = replay(&serde_json::from_slice(&fs::read("docs/mixed.json").unwrap()).unwrap(), "target/artifacts/native.elf");
    let expected: Value = serde_json::from_slice(&fs::read("docs/mixed-groups.json").unwrap()).unwrap();
    assert_eq!(data, expected);
}

#[test]
#[ignore = "requires the separate pinned development compiler"]
fn development() {
    let input = std::env::var("SPORE_RECEIPTS").unwrap_or_else(|_| "research/mixed-bundle/mixed.json".into());
    let data = replay(&serde_json::from_slice(&fs::read(input).unwrap()).unwrap(), "target/mixed-review/receipt.elf");
    fs::write("target/mixed-review/groups.json", serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
}

#[test]
#[ignore = "requires the separate pinned development compiler"]
fn development_cases() {
    let elf = fs::read("target/mixed-review/receipt.elf").unwrap();
    let mut results = vec![];
    for (name, count) in [("lifecycle", 50), ("transfers", 37), ("transport", 6)] {
        let rows: Vec<Value> = serde_json::from_slice(&fs::read(format!("docs/native-{name}.json")).unwrap()).unwrap();
        assert_eq!(rows.len(), count);
        for (i, row) in rows.iter().enumerate() {
            let next = if name == "lifecycle" { lifecycle::rerun(&elf, row) } else { transfers::rerun(&elf, row) };
            for field in ["exit", "tx_bytes", "type_args", "data_hash"] {
                assert_eq!(row["native"][field], next[field], "{name} {i} {field}");
            }
            results.push(json!({"suite":name,"row":i,"development":next}));
        }
    }
    fs::write("target/mixed-review/cases.json", serde_json::to_string_pretty(&results).unwrap() + "\n").unwrap();
}
