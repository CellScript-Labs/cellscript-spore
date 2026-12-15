// SPDX-License-Identifier: MIT
use super::*;
use ckb_testtool::ckb_types::core::ScriptHashType;
use wire::{address, bytes, envelope, table, word};

fn code_hash(name: &str, translated: bool) -> packed::Byte32 {
    let file = if translated { format!("target/artifacts/{name}.elf") } else { format!(".deps/spore/build/release/{name}") };
    packed::CellOutput::calc_data_hash(&Bytes::from(std::fs::read(file).unwrap()))
}

fn execute(elf: &[u8], kind: usize, change: &str, exit: i8, translated: bool) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let mut wallet = |n| ctx.build_script_with_hash_type(&aux, ScriptHashType::Data2, vec![n; 20].into()).unwrap();
    let alice = wallet(1);
    let bob = wallet(2);
    let outsider = wallet(3);
    let mint = matches!(kind, 3 | 5 | 8);
    let burn = matches!(kind, 7 | 10);
    let point = packed::OutPoint::new_builder().tx_hash([0x55; 32].pack()).index(37u32).build();
    let input = packed::CellInput::new_builder().previous_output(point.clone()).since(42u64).build();
    let id = cellscript::ckb_blake2b256(&[input.as_slice(), &1u64.to_le_bytes()].concat()).to_vec();
    let mut cluster_id = if kind <= 4 { id.clone() } else { vec![0x18; 32] };
    let proxy_id = if kind == 5 { id } else { vec![0x21; 32] };
    let mut args = if (5..=7).contains(&kind) { proxy_id.clone() } else { cluster_id.clone() };
    match change {
        "incorrect id" => args[0] ^= 1,
        "suffix" => args.push(0),
        "price args" => args.extend(30u64.to_le_bytes()),
        _ => {}
    }
    let ty = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, args.into()).unwrap();
    let make = |lock: &packed::Script, script: Option<packed::Script>, ckb: u64| {
        packed::CellOutput::new_builder().capacity(ckb * 100_000_000).type_(script.pack()).lock(lock.clone()).build()
    };
    let mut builder = TransactionBuilder::default().input(input);
    let mut data = if kind <= 4 {
        let mut fields = vec![bytes(if change == "empty name" { b"" } else { b"group" }), bytes(b"hello"), vec![]];
        if change == "extension absent" {
            fields[2] = bytes(&[11; 32]);
        }
        if change == "extra field" {
            fields.push(vec![12, 34]);
        }
        if change == "v1" {
            fields.pop();
        }
        table(&fields)
    } else if kind <= 7 {
        cluster_id.clone()
    } else {
        vec![0x45; 32]
    };
    if change == "empty data" {
        data.clear();
    }
    if kind == 5 || kind == 8 {
        let mut dep_args = if kind == 5 { cluster_id.clone() } else { proxy_id.clone() };
        if matches!(change, "paid" | "short payment" | "duplicate agent") {
            let amount = if change == "short payment" { 100_300_000_001u64 } else { 100_300_000_000 };
            dep_args.extend(amount.to_le_bytes());
        }
        if change == "unknown price" {
            dep_args.push(0);
        }
        let name = if change == "wrong dep code" {
            "spore"
        } else if kind == 5 {
            "cluster"
        } else {
            "cluster_proxy"
        };
        let dep_type = packed::Script::new_builder()
            .hash_type(ScriptHashType::Data1)
            .code_hash(code_hash(name, translated))
            .args(Bytes::from(dep_args).pack())
            .build();
        if kind == 8 {
            data = dep_type.calc_script_hash().as_slice().to_vec();
        }
        let owner = if change == "wrong owner" {
            &outsider
        } else if kind == 8 {
            &bob
        } else {
            &alice
        };
        let body = if change == "wrong args" { vec![0; 32] } else { cluster_id.clone() };
        if change != "missing dep" {
            let dep = ctx.create_cell(make(owner, Some(dep_type), 1000), body.into());
            builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
        }
    }
    ctx.create_cell_with_out_point(
        point,
        make(&alice, (!mint).then_some(ty.clone()), 3000),
        if mint { Bytes::new() } else { data.clone().into() },
    );
    if change == "modified" {
        *data.last_mut().unwrap() ^= 1;
    }
    let pay = if kind == 8 { &bob } else { &alice };
    builder = builder.output(make(pay, None, 403)).output_data(Bytes::new().pack());
    if !burn {
        let ckb = if kind == 8 { 600 } else { 1000 };
        builder = builder.output(make(&bob, Some(ty.clone()), ckb)).output_data(Bytes::from(data.clone()).pack());
    }
    if change == "duplicate agent" {
        let sibling = ty.clone().as_builder().args(Bytes::from(vec![0x77; 32]).pack()).build();
        builder = builder.output(make(&outsider, Some(sibling), 1000)).output_data(Bytes::from(data.clone()).pack());
    }
    if change == "two outputs" {
        builder = builder.output(make(&bob, Some(ty.clone()), 1000)).output_data(Bytes::from(data.clone()).pack());
    }
    if change == "wrong action id" {
        cluster_id[0] ^= 1;
    }
    let from = address(alice.as_slice());
    let to = address(if change == "wrong recipient" { outsider.as_slice() } else { bob.as_slice() });
    let mut fields = vec![cluster_id];
    if (5..=8).contains(&kind) {
        fields.push(proxy_id);
    }
    if !mint {
        fields.push(from);
    }
    if !burn {
        fields.push(to);
    }
    if kind == 3 {
        let mut digest = cellscript::ckb_blake2b256(&data).to_vec();
        if change == "wrong digest" {
            digest[0] ^= 1;
        }
        fields.push(digest);
    }
    let mut body = [word(kind), table(&fields)].concat();
    if change == "invalid action" {
        body[4] ^= 1;
    }
    if change == "wrong tag" {
        body[0] = 1;
    }
    let message = envelope(ty.calc_script_hash().as_slice(), &body);
    if change != "missing action" {
        builder = builder.witness(Bytes::from(message).pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let row = observe(&ctx, &tx, &ty, ScriptGroupType::Type, elf, exit == 0);
    assert_eq!(row["exit"], exit);
    row
}

#[test]
fn authority() {
    let mut rows = vec![];
    for (tag, name, exit) in [
        (3, "mint", 0),
        (3, "extra field", 0),
        (3, "suffix", 0),
        (3, "incorrect id", 53),
        (3, "empty name", 52),
        (3, "extension absent", 54),
        (3, "wrong digest", 12),
        (3, "empty data", 5),
        (3, "v1", 5),
        (3, "two outputs", 50),
        (4, "transfer", 0),
        (4, "modified", 51),
        (4, "wrong action id", 12),
        (4, "wrong recipient", 13),
        (4, "invalid action", 9),
        (4, "wrong tag", 11),
        (4, "missing action", 8),
        (5, "mint", 0),
        (5, "price args", 0),
        (5, "suffix", 33),
        (5, "missing dep", 6),
        (5, "wrong dep code", 6),
        (5, "incorrect id", 32),
        (5, "wrong owner", 7),
        (5, "two outputs", 30),
        (6, "transfer", 0),
        (6, "modified", 31),
        (6, "wrong recipient", 13),
        (6, "wrong action id", 12),
        (7, "burn", 0),
        (7, "wrong action id", 12),
        (8, "mint", 0),
        (8, "missing dep", 43),
        (8, "wrong dep code", 46),
        (8, "wrong args", 42),
        (8, "unknown price", 45),
        (8, "paid", 0),
        (8, "short payment", 44),
        (8, "duplicate agent", 47),
        (8, "two outputs", 40),
        (9, "transfer", 0),
        (9, "modified", 41),
        (9, "empty data", 41),
        (9, "wrong recipient", 13),
        (10, "burn", 0),
        (10, "wrong action id", 12),
    ] {
        let program = match tag {
            3 | 4 => "cluster",
            5..=7 => "cluster_proxy",
            _ => "cluster_agent",
        };
        eprintln!("case {tag}: {name} upstream");
        let rust = std::fs::read(format!(".deps/spore/build/release/{program}")).unwrap();
        let elf = std::fs::read(format!("target/artifacts/{program}.elf")).unwrap();
        let a = execute(&rust, tag, name, exit, false);
        eprintln!("case {tag}: {name} translated");
        let b = execute(&elf, tag, name, exit, true);
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        rows.push(json!({"program":program,"tag":tag,"case":name,"upstream":a,"cellscript":b}));
    }
    std::fs::write("target/clusters.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(std::fs::read("target/clusters.json").unwrap(), include_bytes!("../../docs/clusters.json"));
}
