// SPDX-License-Identifier: MIT
//! Isolate the evidence boundary of a fixed-byte zero check.
fn main() {
    for (ty, guard) in [("Hash", "sender == Hash::zero()"), ("ScriptHash", "sender.0 == Hash::zero().0")] {
        let source = format!("module study::compare;\npublic action validate(witness sender: {ty}) {{ require {guard}; }}\n");
        let dir = format!("target/comparison/{ty}");
        std::fs::create_dir_all(&dir).unwrap();
        let file = format!("{dir}/main.cell");
        std::fs::write(&file, source).unwrap();
        let options = cellscript::CompileOptions {
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            ..Default::default()
        };
        let program = cellscript::compile_file_with_entry_action(&file, options, "validate").unwrap();
        program.validate().unwrap();
        let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
        println!("{ty} {:?} {}", strict.issues, program.artifact_bytes.len());
    }
}
