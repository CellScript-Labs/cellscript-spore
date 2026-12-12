# CellScript feedback · Spore

## Evidence boundary · High · Open

Run `./scripts/check.sh` and inspect [the paired observations](docs/transfers.json). The `DifferentMime` JPEG transfer passes Rust and fails the restricted CellScript entry. The transfer subset explicitly admits text/plain. General MIME, compatible extensions, Lua, the lifecycle, both assurance modes and signed replay remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Typed views and witness helpers · Medium · Documentation

On 1f465296, replace `witness::byte(source::input(position), start + i)` in `matches_from` with `witness::byte(a, start + i)` and run `cargo run --locked` after preparation. The typed InputView is rejected for this read, even though the optimizer unit example in `src/ir/optimize.rs` uses that shape. The generic diagnostic says a witness view is required. Explain the distinction between cell views and witness sources at the diagnostic site and test the optimized pattern through the full public frontend. The production of the fused Cell data equality helper is independently verified in this project.

## Co-Build schema pinning · High · Interoperability

On 1f465296 run the `ReorderedFields` case in [the paired test](tests/support/transfers.rs). The same SighashAll union ID identifies two upstream layouts. A caller assuming the current Co-Build layout gets Rust code 8 and CellScript code 5. [The older schema](docs/TRANSFERS.md#protocol-revision) is required here. A general bundle check could bind the Molecule schema digest in addition to the union discriminator. This is upstream drift. A compiler regression has not been established.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.
