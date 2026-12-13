# Historical reproduction of E1016 in a private reader

[Resolved on 0.40](../research/selector-diagnostics/) · [#128](https://github.com/CellScript-Labs/CellScript/issues/128). Reproduced on CellScript 0.33.0-alpha.2 at [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, Rust 1.97.1, Linux x86-64. A release regression has yet to be established.

## Reproduction

Run `./scripts/prepare.sh` and `mkdir -p target examples`, then save this file as `target/probe.cell`. Both callers select a fixed, valid source kind.

```cell
module check::source_read;

private fn first(loc: u64) -> u64 {
    return ckb::cell_data_u8(loc, 0);
}

public action verify() {
    require first(source::group_input(0)) == first(source::group_output(0));
}
```

Run this small example with `cargo run --locked --example probe` after saving it to `examples/probe.rs`.

```rust
fn main() {
  let opts=cellscript::CompileOptions {target:Some("riscv64-elf".into()),target_profile:Some("ckb".into()),..Default::default()};
  match cellscript::compile_file_with_entry_action("target/probe.cell",opts,"verify") {
    Ok(p)=>println!("Success: {} bytes",p.artifact_bytes.len()),
    Err(e)=>println!("Error: {e:?}")
  }
}
```

The compiler rejects the helper with `E1016` and `__ckb_cell_data_u8: runtime argument 0 has no resolved source evidence`. The span has start, end, line and column all equal to zero. The scalar parameter erases information needed by the verifier. It takes a separate experiment to determine which expression lost the evidence.

## Control and expected behavior

Replace the CellScript file with the following control. The same invocation emits 1,944 bytes.

```cell
module check::source_read;

private fn first(read_input: bool) -> u64 {
    if read_input { return ckb::cell_data_u8(source::group_input(0), 0); }
    return ckb::cell_data_u8(source::group_output(0), 0);
}

public action verify() {
    require first(true) == first(false);
}
```

The [Spore parser](../src/spore.cell) needs separate wrappers for size and three read widths. Keep unproven sources inadmissible. Report the precise read or parameter span, explain the source requirement and show a typed view or concrete source branch. Consider preserving provenance across private calls when each source kind can be verified. Test both input and output sources and retain a negative case for arbitrary integers. This request concerns generic view handling.
