// SPDX-License-Identifier: MIT
// Included only in the archived replay harness. The synthetic Type and
// OutPoint identify the same code cell in three separate VM contexts.
fn coordinate(domain: u8, index: u32) -> packed::OutPoint {
    packed::OutPoint::new_builder().tx_hash([domain; 32].pack()).index(index).build()
}

fn fixed_program(ctx: &mut Context, elf: &[u8]) -> packed::OutPoint {
    let point = coordinate(0x50, 0);
    let identity = packed::Script::new_builder().code_hash([0x49; 32].pack()).build();
    let output = packed::CellOutput::new_builder().type_(Some(identity).pack()).capacity(200_000 * 100_000_000u64).build();
    ctx.create_cell_with_out_point(point.clone(), output, Bytes::copy_from_slice(elf));
    point
}

#[test]
fn checked_byte_pairs() {
    use std::fs;
    let mut observations = Vec::new();
    let upstream = fs::read("target/upstream.elf").unwrap();
    for (kind, count) in
        [("lifecycle", 50), ("transfers", 53), ("native-lifecycle", 50), ("native-transfers", 37), ("native-transport", 6)]
    {
        let native = kind.starts_with("native-");
        let entry = if native { "apply_spore" } else { "verify" };
        let load = |side| fs::read(format!("target/{side}/{entry}/compiled.elf")).unwrap();
        let before = load("before");
        let after = load("after");
        let fixtures: Vec<Value> = serde_json::from_slice(&fs::read(format!("docs/{kind}.json")).unwrap()).unwrap();
        assert_eq!(fixtures.len(), count, "{kind}");
        for (i, row) in fixtures.iter().enumerate() {
            let expected = &row[if native { "native" } else { "upstream" }]["exit"];
            assert!(expected.is_i64());
            let accepted = expected == 0;
            let run = |guest: &[u8]| {
                let result = match kind {
                    "lifecycle" => lifecycle::execute(
                        guest,
                        serde_json::from_value(row["case"].clone()).unwrap(),
                        row["phase"] == "burn",
                        accepted,
                        false,
                    ),
                    "transfers" => transfers::execute(
                        guest,
                        serde_json::from_value(row["variation"].clone()).unwrap(),
                        row["content_bytes"].as_u64().unwrap() as usize,
                        accepted,
                        transfers::Entry::CoBuild,
                    ),
                    "native-lifecycle" => lifecycle::rerun(guest, row),
                    _ => transfers::rerun(guest, row),
                };
                assert_eq!(&result["exit"], expected, "{kind}/{i}");
                result
            };
            let old = run(&before);
            let new = run(&after);
            let reference = (!native).then(|| run(&upstream));
            for candidate in std::iter::once(&new).chain(reference.iter()) {
                for key in ["packed", "inputs", "script_hash", "witnesses_sha256", "type_args", "data_hash"] {
                    assert_eq!(candidate[key], old[key], "{kind}/{i}: {key}");
                }
            }
            assert!(old["packed"].is_string() && old["inputs"].is_array() && old["witnesses_sha256"].is_string());
            observations.push(json!({
                "kind":kind, "index":i, "case":row.get("case").or(row.get("variation")).or(row.get("entry")),
                "phase":row["phase"], "upstream":reference, "before":old, "after":new,
            }));
        }
    }
    assert_eq!(observations.len(), 196);
    fs::write("target/pairs.json", serde_json::to_string_pretty(&observations).unwrap() + "\n").unwrap();
}
