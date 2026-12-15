# Spore in CellScript

The default Authoring v17 build uses typed Co-Build prefixes and carries witness coordinates through helpers. [Cluster, Cluster Proxy and Cluster Agent](docs/CLUSTERS.md) add 46 paired CKB-VM cases. All 46 numeric exits and transaction lengths match the pinned implementations. [Lua registration, payments and execution](docs/EXTENSIONS.md) add 45 exact exit pairs. Both deployments pass all 49 active upstream tests.

## Earlier experiments

[Signed replay on 0.40](research/checked-v17/) covers 3 entries and 252 proof records in each admission mode. Both modes passed 30 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 signed deployment](research/current/)** — The signed transfer and burn keep the external Lock. Both modes reject the misplaced entry because slot 1 has conflicting raw and WitnessArgs claims. The node independently reports exit 25.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**Experimental research.** The [native Type](src/spore.cell) matches 87 mapped business verdicts. One owner [transferred an original and a native Spore atomically](docs/NATIVE_LIFECYCLE.md) and the recipient spent both. The [development Recipe study](research/mixed-bundle/) reproduces the signed bytes and rejects a conflicting layout.

**Original encoding at the public compiler pin.** One Spore Type entry matches 103 paired CKB-VM verdicts and numeric exits for mint, transfer and burn. Both implementations completed a signed lifecycle on a disposable CKB node. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [sporeprotocol/spore-contract](https://github.com/sporeprotocol/spore-contract) at [`9e577ea6b5f2fb9cbf555e9e86effcc037c78039`](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) |
| Original authors | Team Spore Protocol, including Code Monad, liyukun and ashuralyk · [Full upstream history](https://github.com/sporeprotocol/spore-contract/commits/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) |
| Upstream license | MIT, copyright 2023 Team Spore Protocol |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.


## Failure codes in the default build

The mapped Spore Type Script matched **103/103 verdicts and numeric exits** in the original paired corpus. All 58 rejections agreed, up from 1/58 on the historical translation. See the [separate source, signed node trials, costs and replay instructions](research/failure-abi/README.md). The default build now checks both exits on every pair. The raw and native entries share one parser and pass a typed source coordinate through their readers.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

The [Spore Type](token/src/main.cell) derives the mint ID from the first input and output position, validates the Co-Build action on the ordinary path, preserves the entire Cell data during transfer and checks the immortal flag on burn. It supports selected MIME parameters and Cluster authorization paths. The owner's Lock signs the transaction. The [three cluster entries](docs/CLUSTERS.md) include paid Agent creation. The translated entries bind their own dependency identities. Extension execution uses the pinned Lua runtime. General MIME coverage remains open. Changing the ELF changes the Script identity.

[Results and limits](docs/EQUIVALENCE.md) · [103 paired cases](docs/TRANSFERS.md) · [Signed node receipts](docs/SIGNED_NODE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md) · [Handover](docs/HANDOVER.md)

## Reproduce

Use Linux x86-64 with Node 22.18 or later, Git, Bash, curl, xz, tar, LLVM, rustup and standard native build tools. The upstream host tests also use pkg-config and OpenSSL 3 development headers. The first run fetches pinned dependencies. No sibling checkout is required.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.74.0 --profile minimal --target riscv64imac-unknown-none-elf
./scripts/check.sh
./scripts/upstream.sh
```

The first script builds the reference and both CellScript profiles, verifies the ELF, metadata, lowering and source map, repeats all pairs, checks six earlier [predicate cases](docs/measurements.json) separately and recovers the signatures in the saved transactions. The second runs the original suite and loads the translated Type into the upstream Spore tests. CI runs both scripts. Use [the node instructions](docs/SIGNED_NODE.md) to repeat the live experiment.

### Historical replays

Use a full clone for the archived studies. Their scripts restore the exact source and tool pins in isolated directories. Run `research/current/replay.sh` for the earlier two-mode admission study. The default programs use [the current pin](compiler.rev) and [the current signed transactions](docs/signed.json).
