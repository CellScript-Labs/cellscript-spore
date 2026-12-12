# Spore evidence · 2026-12-12

## Reference and coverage

[Upstream revision](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) · [Entry source](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs) · [Entry history](https://github.com/sporeprotocol/spore-contract/commits/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs)

The pinned README supersedes deployment instructions from earlier tags. Pin the actual code cell and version before considering migration.

Spore transfers change custody while preserving permanent data. The Type predicate requires one group input and one group output and compares every data byte, including the final byte of a 300-byte content field. The fixture builds Molecule SporeData with text/plain content and no cluster ID.

Rust Spore and Cluster contracts, Molecule, Co-Build and separately executed extensions such as the Lua extension have different evidence boundaries.

## Paired transfer experiment

See [Co-Build transfers](TRANSFERS.md) for 27 paired cases including one known mismatch. The following results only describe the earlier predicate.

## Permanent data experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 6 cases with 1 expected accept and 5 expected rejections. The test checks all rows against the tracked results. The CellScript source has 12 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2440 | 2501 | 80469 | 101690 | 2656 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

This initial test assumes successful decoding. The transfer experiment separately measures Molecule and Co-Build checks. Extensions, creation, destruction, proxy and agent authorization remain open.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, signed node run, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
