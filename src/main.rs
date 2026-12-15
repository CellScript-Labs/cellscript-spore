use camino::Utf8Path;
use cellscript::CompileOptions;
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use sha2::{Digest, Sha256};
use std::fs;

fn main() {
    for (name, entry) in [
        ("native", "apply_spore"),
        ("main", "verify"),
        ("spore", "verify"),
        ("cluster", "cluster"),
        ("cluster_proxy", "cluster_proxy"),
        ("cluster_agent", "cluster_agent"),
        ("extension", "extension"),
    ] {
        let src = match name {
            "spore" => "token/src/main.cell",
            "extension" => "lua/src/main.cell",
            "main" => "predicate/src/main.cell",
            _ => "src/spore.cell",
        };
        let file = Utf8Path::new("target/artifacts").join(format!("{name}.elf"));
        let opts = CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() };
        let program = cellscript::compile_file_with_entry_action(src, opts, entry).unwrap_or_else(|e| panic!("{src}: {e:?}"));
        program.validate().unwrap();
        if matches!(name, "spore" | "native") {
            let record = program.verified_lowering_record.as_ref().unwrap();
            let calls = record
                .typed_semantics
                .entries
                .iter()
                .flat_map(|entry| &entry.blocks)
                .flat_map(|block| &block.operations)
                .filter_map(|operation| operation.call.as_ref());
            assert!(calls.clone().any(|call| call.target == "__ckb_cell_data_equal"));
            assert!(calls.clone().any(|call| call.target == "__ckb_hash_data_packed"));
        }
        program.write_to_path(&file).unwrap();
        let meta = program.default_metadata_path(&file);
        program.write_metadata_to_path(&meta).unwrap();
        let (record, map) = program.write_verified_artifact_sidecars(&file).unwrap().unwrap();
        let report = check_bundle(
            &fs::read(&file).unwrap(),
            &fs::read(meta).unwrap(),
            &fs::read(record).unwrap(),
            &fs::read(map).unwrap(),
            &CheckerBudgets::default(),
        )
        .unwrap();
        assert!(!report.semantic_equivalence_claimed);
        let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
        println!(
            "{name}   bytes={}   sha256={}   proof_records={}   strict_issues={}",
            program.artifact_bytes.len(),
            hex::encode(Sha256::digest(&program.artifact_bytes)),
            program.metadata.runtime.proof_plan.len(),
            strict.issue_count
        );
        assert_eq!(strict.issue_count, 0, "{name}: {:?}", strict.issues);
    }
}
