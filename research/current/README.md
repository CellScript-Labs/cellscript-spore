# Signed deployment on CellScript 0.40

The signed transfer and burn keep the external Lock. Both modes reject the misplaced entry because slot 1 has conflicting raw and WitnessArgs claims. The node independently reports exit 25.

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) produced a 28864-byte executable with 78 ProofPlan records. Its [signed projections](evidence.json) bind the new script and transaction identities. [The control](../mixed-bundle/) retains the earlier deployment. A new data hash requires its own deployment review. This experiment leaves existing Cells and production authorizations unchanged.

| Projection | Packed bytes |
| --- | ---: |
| transfer | 1376 |
| burn | 922 |
| misplaced | Refused before materialization |

The VM comparison covers 87 lifecycle and transfer cases and six transport controls. The entry and wallet slots remain independent. A different executable identity still requires a new deployment.

## Reproduce

Use a full clone with the [normal prerequisites](../../README.md), Node 22.18 or later and the pinned Rust toolchains. Run `./research/current/replay.sh`. It extracts [the original translation](translation.rev) under `target` and checks the new receipts with both SDKs and the VM. The final [comparison](compare.mjs) checks the executable digest, proof count, signed identities and per-step properties against the prior run. Set `CELLSCRIPT_REPO` and `CKB_SDK_REPO` to local Git checkouts to reuse pinned objects. The study covers the listed fixtures only.

## Same-source VM comparison

| Measurement over 93 rows | [c4a998a8](../mixed-bundle/cases.json) | [b52e7e278](cases.json) |
| --- | ---: | ---: |
| ELF bytes | 29,008 | 28,864 |
| Sum of group cycles | 3,038,782 | 3,033,922 |
| Peak guest stack bytes | 14,528 | 10,208 |
| Peak touched guest bytes | 49,152 | 45,056 |

Every case used fewer group cycles. The two runs agree on exit, data hash, transaction length and Type arguments. Witness digests differ in 90 cases. The table compares matched semantic scenarios across deployment identities. It cannot isolate an individual compiler pass.
