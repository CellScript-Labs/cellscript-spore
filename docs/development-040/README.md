# Spore Type on the 0.40 development branch

This separate experiment keeps the public compiler pin and snapshots intact. The [comparison record](comparison.json) pins the translation, compilers, executables and per-corpus file hashes. The two development commits were local at measurement time. Reproduction of those builds requires those Git objects.

The tables compare public `1f465296` with local `5ee88b677` on the same translation sources and fixed upstream programs. The pre-fix control `3ebcd53b` and the current development compiler produced identical ELF bytes. The differences below therefore predate the selector and native build corrections. The development change requires metadata schema 80. Regenerate proof records and any metadata-bound bundles on upgrade.

| Public and replay data | Pairs | Group cycles, sum | Peak stack displacement, bytes | Peak touched bytes | Cases with more cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| [transfers.json](../transfers.json) · [replay](transfers.json) | 53 | 2,909,339 → 2,870,774 | 10,752 → 9,632 | 53,248 → 53,248 | 0 |
| [lifecycle.json](../lifecycle.json) · [replay](lifecycle.json) | 50 | 2,277,019 → 2,233,428 | 10,752 → 9,792 | 53,248 → 53,248 | 0 |

ELF length changed from 36,312 to 33,520 bytes. The selected EffectFacts matched. Runtime ProofPlan record counts were 84, 101 and 109 for the public, pre-fix and current builds respectively. The strict report returned zero issues. Record counts reflect the compiler's description of checks and do not establish equivalence.

## Reproduction and limits

Run `./scripts/check.sh` at the recorded source revision for the public control. Use a separate scratch copy for each development revision. Select `Action(verify)` from `src/spore.cell` with Rust 1.97.1, the CKB profile and RISC-V ELF target. Validate the artifact and check the sidecars independently. Match its digest to the comparison record before replay.

Run the two `paired_` tests in `tests/replay.rs` with the original harness and the new `target/artifacts/spore.elf`. Keep the original upstream dependencies.

The original tests write measurement files under `target/` before checking the public snapshots. Each development replay reached that final comparison and failed there. Keep that failure visible. Compare the generated file to the separate replay file linked above and check the upstream rows, fixture parameters, transaction sizes and exits against the public data. Two runs produced identical measurement files. All 103 upstream rows and translated exit values were preserved. Script hashes and dependent digests can change when replacing an ELF. No deployment or full protocol equivalence is claimed.
