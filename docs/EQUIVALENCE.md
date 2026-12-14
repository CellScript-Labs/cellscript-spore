# Spore evidence · 2026-12-14

## Reference and coverage

[Upstream revision](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) · [Entry source](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs) · [Entry history](https://github.com/sporeprotocol/spore-contract/commits/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs)

## Evidence by scope

| Evidence | Result | Boundary |
| --- | --- | --- |
| [Paired VM observations](TRANSFERS.md) | 37 mints, 53 transfers, 13 burns. All verdicts agree | 58/58 rejection codes agree in this corpus |
| [Upstream tests](../scripts/upstream.sh) | 49 original tests pass, 1 ignored. The replacement passes all 28 Spore tests | 16 of the 28 expect a panic and cannot isolate the reason by themselves |
| [Signed integration chain](SIGNED_NODE.md) | Two deployments and six signed transactions committed. 18 negative dry runs rejected | One unclustered lifecycle per program. CI checks saved receipts offline |
| [Artifact checks](../src/main.rs) | 151 ProofPlan records, no strict findings, 22 context reads, no lifecycle or process operations in EffectFacts | Structural and metadata checks. No general equivalence or two-mode bundle claim |

The [Spore Type](../src/spore.cell) performs explicit group reads. The creation, transfer and burn cases are transaction-level outcomes. EffectFacts reports the direct context reads used by the program. It does not reconstruct lifecycle roles from this control flow. The accompanying Cluster contracts, external extensions, owner Locks and deployment configuration have independent semantics.

The [reference entry](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs) executes extension logic in addition to the operations exercised here. The translation declines extension keys and required mutants. The MIME parser accepts a limited ASCII grammar. Fees, extension payments and Lua execution have no acceptance evidence. No public deployment identity has been established. Changing code hashes affects group identity, dependencies, action selectors and signatures. See [handover](HANDOVER.md).

## Permanent data experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `3a591203`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 6 cases with 1 expected accept and 5 expected rejections. The test checks all rows against the tracked results. The CellScript source has 12 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2,368 | 2,429 | 80,433 | 101,550 | 1,488 | 12,288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.
