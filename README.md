# Spore in CellScript

**Experimental research.** The transfer subset agrees on 26 of 27 paired CKB-VM cases. A valid JPEG transfer remains unsupported. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [sporeprotocol/spore-contract](https://github.com/sporeprotocol/spore-contract) at [`9e577ea6b5f2fb9cbf555e9e86effcc037c78039`](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) |
| Original authors | Team Spore Protocol, including Code Monad, liyukun and ashuralyk · [Full upstream history](https://github.com/sporeprotocol/spore-contract/commits/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) |
| Upstream license | MIT, copyright 2023 Team Spore Protocol |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

Spore transfers change custody while preserving permanent data. The Type predicate requires one group input and one group output and compares every data byte, including the final byte of a 300-byte content field. The fixture builds Molecule SporeData with text/plain content and no cluster ID.

[Transfer source](src/transfer.cell) · [Paired replay](docs/TRANSFERS.md) · [Original entry](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The transfer entry checks text/plain SporeData with optional cluster bytes and a seal-first Co-Build TransferSpore action. General MIME and extension semantics, payments, creation, destruction, proxy and agent authorization remain open. The earlier six-case [permanent data predicate](src/main.cell) is a separate experiment.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, tar and LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.74.0 --profile minimal --target riscv64imac-unknown-none-elf
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The paired test compares `target/transfers.json` with [the saved results](docs/transfers.json). The earlier predicate replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
