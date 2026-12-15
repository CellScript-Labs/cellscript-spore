// SPDX-License-Identifier: MIT
use super::*;
use ckb_testtool::ckb_types::core::ScriptHashType;
use std::fs;

const LUA: &str = ".deps/spore/build/release/spore_extension_lua";
const REGISTER: &str = "target/artifacts/extension.elf";
const EVALUATE: &str = "target/artifacts/evaluate.elf";
const LIB: &str = ".deps/spore/contracts/spore_extension_lua/lua/libckblua.so";

fn dep(p: packed::OutPoint) -> packed::CellDep {
    packed::CellDep::new_builder().out_point(p).build()
}

fn execute(op: &str, case: &str, translated: bool, exit: i8) -> Value {
    let registration = op.starts_with("register");
    let mint = matches!(op, "register" | "mint");
    let burn = matches!(op, "register-burn" | "burn");
    let program = match (registration, translated) {
        (true, false) => LUA,
        (true, true) => REGISTER,
        (false, false) => "target/upstream.elf",
        (false, true) => "target/artifacts/spore.elf",
    };
    let elf = fs::read(program).unwrap();
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(&elf));
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let owner = ctx.build_script_with_hash_type(&aux, ScriptHashType::Data2, vec![1; 20].into()).unwrap();
    let receiver = ctx.build_script_with_hash_type(&aux, ScriptHashType::Data2, vec![2; 20].into()).unwrap();
    let point = packed::OutPoint::new_builder().tx_hash([0x71; 32].pack()).index(23u32).build();
    let input = packed::CellInput::new_builder().previous_output(point.clone()).since(42u64).build();
    let id = cellscript::ckb_blake2b256(&[input.as_slice(), &1u64.to_le_bytes()].concat());
    let mut args = id.to_vec();
    match case {
        "wrong id" => args[0] ^= 1,
        "short id" => args.truncate(31),
        "bad args" => args.push(0),
        "paid" if registration => args.extend(200u64.to_le_bytes()),
        _ => {}
    }
    let ty = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, args.into()).unwrap();
    let make = |lock: &packed::Script, script: Option<packed::Script>, amount: u64| {
        packed::CellOutput::new_builder().capacity(amount).type_(script.pack()).lock(lock.clone()).build()
    };
    let mut tx = TransactionBuilder::default().input(input);
    let lua = match (case, op) {
        ("syntax", _) => "this is not a program ???",
        (_, "register") => "assert(spore_ext_mode == 0)",
        (_, "mint") => "assert(spore_ext_mode == 1 and spore_output_index == 1)",
        (_, "transfer") => "assert(spore_ext_mode == 2 and spore_input_index == 0 and spore_output_index == 1)",
        (_, "burn") => "assert(spore_ext_mode == 3 and spore_input_index == 0)",
        _ => "print('registered')",
    };
    let data = if registration {
        if mint && translated && case != "missing evaluator" {
            tx = tx.cell_dep(dep(ctx.deploy_cell(fs::read(EVALUATE).unwrap().into())));
        }
        lua.as_bytes().to_vec()
    } else {
        let registration_code = if translated { REGISTER } else { LUA };
        let mut extension = vec![0xab; 32];
        match case {
            "short price" => extension.push(1),
            "paid" | "underpaid" | "custom" => extension.extend(200u64.to_le_bytes()),
            _ => {}
        }
        if case == "custom" {
            extension.extend([3, 4]);
        }
        let reference = if case == "other code" { ALWAYS_SUCCESS.clone() } else { fs::read(registration_code).unwrap().into() };
        let target = packed::Script::new_builder()
            .hash_type(ScriptHashType::Data1)
            .code_hash(packed::CellOutput::calc_data_hash(&reference))
            .args(Bytes::from(extension).pack())
            .build();
        if case == "shifted dep" || case == "two-digit dep" {
            let count = if case == "shifted dep" { 3 } else { 10 };
            for _ in 0..count {
                tx = tx.cell_dep(dep(ctx.create_cell(make(&receiver, None, 100_000_000_000), Bytes::new())));
            }
        }
        if case != "missing extension" {
            let out = ctx.create_cell(make(&owner, Some(target), 100_000_000_000), Bytes::copy_from_slice(lua.as_bytes()));
            tx = tx.cell_dep(dep(out));
        }
        if case != "missing program" {
            tx = tx.cell_dep(dep(ctx.deploy_cell(fs::read(LUA).unwrap().into())));
        }
        let id = "ab".repeat(32);
        let alt = "de".repeat(32);
        let param = match case {
            "bad hex" => "yy".repeat(32),
            "empty" => String::new(),
            "short" => id[..63].to_owned(),
            "uppercase" => id.to_uppercase(),
            "other id" => alt,
            "list" => format!("{id},{alt}"),
            "duplicate" => format!("{id},{}", id.to_uppercase()),
            "duplicate later" => format!("{id};a=\"x\"; mutant[]={alt},{id}"),
            "quoted separator" => format!("{id};a=\";mutant[]={alt}\"; mutant[]={alt},{id}"),
            "duplicate before lookup" => format!("{alt},{alt}"),
            "trailing comma" => format!("{id},"),
            "immortal" => format!("{id};immortal=true"),
            _ => id,
        };
        wire::spore_data(format!("text/plain;mutant[]={param}").as_bytes(), b"hello")
    };
    if case != "missing library" {
        tx = tx.cell_dep(dep(ctx.deploy_cell(fs::read(LIB).unwrap().into())));
    }
    let before = make(&owner, (!mint).then_some(ty.clone()), 100_000_000_000);
    let raw = if mint { Bytes::new() } else { Bytes::from(data.clone()) };
    ctx.create_cell_with_out_point(point, before.clone(), raw.clone());
    if case == "two inputs" || case == "both doubled" {
        let input = ctx.create_cell(before, raw);
        tx = tx.input(packed::CellInput::new_builder().previous_output(input).build());
    }
    let price = if case == "underpaid" { 199 } else { 200 };
    tx = tx.output(make(&owner, None, 100_000_000_000 + price)).output_data(Bytes::new().pack());
    if !burn {
        let mut after = data;
        if case == "mutated" {
            after[0] ^= 1;
        }
        let count = if case == "two outputs" || case == "both doubled" { 2 } else { 1 };
        for _ in 0..count {
            tx = tx.output(make(&receiver, Some(ty.clone()), 100_000_000_000)).output_data(Bytes::from(after.clone()).pack());
        }
    }
    let tx = ctx.complete_tx(tx.build());
    let limit = 100_000_000;
    let verdict = ctx.verify_tx(&tx, limit);
    let cost = cost_trace::measure(&ctx, &tx, &ty, ScriptGroupType::Type, limit);
    assert_eq!(cost.exit_code, Some(exit), "{op} {case} translated={translated}: {verdict:?} {:?}", cost.unavailable_reason);
    assert_eq!(verdict.is_ok(), exit == 0);
    assert_eq!(cost.status, "measured", "{:?}", cost.unavailable_reason);
    let generations = cost
        .vms
        .iter()
        .map(|vm| {
            json!({
                "sha256":vm.program_sha256, "instructions": vm.instructions.values().sum::<u64>(),
                "ecalls":vm.syscalls.values().sum::<u64>(), "stack_bytes":vm.observed_stack_bytes,
                "touched_bytes":vm.touched_guest_page_bytes
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(generations[0]["sha256"], hex::encode(Sha256::digest(&elf)));
    assert_eq!(tx.witnesses().len(), 0);
    if generations.len() == 2 {
        let executed = if registration { EVALUATE } else { LUA };
        assert_eq!(generations[1]["sha256"], hex::encode(Sha256::digest(fs::read(executed).unwrap())));
    }
    if exit == 0 && ((!registration) || (mint && translated)) {
        assert_eq!(generations.len(), 2);
    }
    json!({"exit":exit,"elf_bytes":elf.len(),"tx_bytes":tx.data().as_slice().len(),
        "witness_bytes":tx.witnesses().as_slice().len(),"payload_bytes":0,
        "group_cycles":cost.authoritative_cycles,"tx_cycles":verdict.ok(),"generations":generations})
}

#[test]
fn extension_lifecycles() {
    let mut rows = vec![];
    for (op, cases) in [
        (
            "register",
            &[
                ("ordinary", 0),
                ("paid", 0),
                ("syntax", -3),
                ("wrong id", 19),
                ("short id", 19),
                ("bad args", 20),
                ("two outputs", 67),
                ("missing library", 24),
            ][..],
        ),
        ("register-transfer", &[("ordinary", 0), ("mutated", 15), ("two inputs", 68), ("both doubled", 67)]),
        ("register-burn", &[("ordinary", 18)]),
        (
            "mint",
            &[
                ("ordinary", 0),
                ("paid", 0),
                ("underpaid", 72),
                ("short price", 74),
                ("custom", 0),
                ("uppercase", 0),
                ("other code", 71),
                ("missing extension", 71),
                ("other id", 71),
                ("list", 0),
                ("duplicate", 86),
                ("duplicate later", 86),
                ("quoted separator", 84),
                ("duplicate before lookup", 86),
                ("trailing comma", 85),
                ("bad hex", 85),
                ("short", 85),
                ("empty", 85),
                ("syntax", -3),
                ("missing library", 24),
                ("missing program", 1),
                ("shifted dep", 0),
                ("two-digit dep", 23),
            ],
        ),
        ("transfer", &[("ordinary", 0), ("underpaid", 0), ("syntax", -3), ("missing extension", 71)]),
        ("burn", &[("ordinary", 0), ("underpaid", 0), ("immortal", 65), ("syntax", -3), ("missing extension", 71)]),
    ] {
        for &(case, exit) in cases {
            eprintln!("{op} {case}");
            let upstream = execute(op, case, false, exit);
            let cellscript = execute(op, case, true, exit);
            let extra = if op == "register" { 37 } else { 0 };
            assert_eq!(cellscript["tx_bytes"].as_u64().unwrap(), upstream["tx_bytes"].as_u64().unwrap() + extra);
            rows.push(json!({"op":op,"case":case,"upstream":upstream,"cellscript":cellscript}));
        }
    }
    execute("register", "missing evaluator", true, 24);
    fs::write("target/extensions.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(json!(rows), serde_json::from_slice::<Value>(&fs::read("docs/extensions.json").unwrap()).unwrap());
}
