# CellScript feedback · Spore

## Evidence boundary · High · Open

Run `./scripts/check.sh` and inspect [the paired observations](docs/transfers.json). The former JPEG mismatch was a limitation of the initial translation. The new token parser accepts it and all 37 pairs agree. MIME parameters, extension verification and signed node inclusion remain outside these cases.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Typed views and witness helpers · Medium · Documentation

On 1f465296, replace `witness::byte(source::input(position), start + i)` in `matches_from` with `witness::byte(a, start + i)` and run `cargo run --locked` after preparation. The typed InputView is rejected for this read, even though the optimizer unit example in `src/ir/optimize.rs` uses that shape. The generic diagnostic says a witness view is required. Explain the distinction between cell views and witness sources at the diagnostic site and test the optimized pattern through the full public frontend. The production of the fused Cell data equality helper is independently verified in this project.

## Co-Build schema pinning · High · Interoperability

On 1f465296 run the `ReorderedFields` case in [the paired test](tests/support/transfers.rs). The same SighashAll union ID identifies two upstream layouts. A caller assuming the current Co-Build layout gets Rust code 8 and CellScript code 5. [The older schema](docs/TRANSFERS.md#protocol-revision) is required here. A general bundle check could bind the Molecule schema digest in addition to the union discriminator. This is upstream drift. A compiler regression has not been established.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/transfers.json) for the [translated entry](src/transfer.cell). For example, `DuplicateInput` returns 68 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 37 verdicts agree, but 21 of 21 rejections have different numbers. Two different input sizes share the Mutated label. Use the row number to locate the exact witness.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 6 | `DuplicateInput` | 68 | 5 |
| 7 | `DuplicateOutput` | 67 | 5 |
| 8 | `Mutated` | 61 | 5 |
| 9 | `Mutated` | 61 | 5 |
| 10 | `BadData` | 62 | 5 |
| 11 | `WrongId` | 12 | 5 |
| 12 | `WrongSender` | 13 | 5 |
| 13 | `WrongReceiver` | 13 | 5 |
| 14 | `OtherScript` | 10 | 5 |
| 15 | `DuplicateAction` | 10 | 5 |
| 16 | `NoMessage` | 8 | 5 |
| 17 | `WrongUnion` | 8 | 5 |
| 18 | `ReorderedFields` | 8 | 5 |
| 19 | `BadTable` | 8 | 5 |
| 20 | `ExtraMessage` | 8 | 5 |
| 25 | `ChangedCluster` | 61 | 5 |
| 33 | `NoSeparator` | 80 | 5 |
| 34 | `BadMain` | 81 | 5 |
| 35 | `EmptySubtype` | 80 | 5 |
| 36 | `NonUtf8` | 80 | 5 |
| 37 | `BadExtension` | 85 | 5 |
