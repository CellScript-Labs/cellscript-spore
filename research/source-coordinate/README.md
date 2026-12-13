# One-word source coordinates and signed Spore transactions

The compiler at [48f9aa41b](compiler.rev) passes an immutable
`SourceView` as a tagged coordinate. The translated Type now occupies
32,952 ELF bytes, 16 fewer than [the previous revision](../fused-conditions/).
The other two entries have the same hashes as before. Across the two
receipts, 13 transactions committed including setup. All 31 rejection
controls matched their deployment, first failing group and exit code.
Run `node research/source-coordinate/compare.mjs` to repeat the comparison.

## SDK projection

Run the [SDK replay](sdk.sh) with Node 22.18 or later and the same
`CELLC` as the node replay below. The two arguments are full Git clones
containing [the compiler pin](compiler.rev) and [CKB SDK pin](../mixed-bundle/sdk.rev).

```sh
research/source-coordinate/sdk.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The [driver change](sdk.patch) pins the new deployed hash. Developer mode
recompiles the frozen source. Architect mode checks independent lowering
and source-map evidence. The [entry checks](binding.mjs) compare both
metadata records with the measured ELF, 78 plan records and effect
digest. Both paths reproduced every byte of the 1,376-byte transfer
and 922-byte burn in [the mixed deployment](mixed.json), including the
external wallet and extra witness. Both refused the misplaced native
request and a Recipe with the wrong port. The two TypeScript builders
reproduced the entry bytes. [The observations](sdk.json) apply to the
native Type. The original Type and wallet retain their own verification.

## Node replay

[Two separate lifecycles](signed.json) cover mint, transfer and burn
under the original and translated Type, with nine rejections each.
[The mixed deployment](mixed.json) adds two mints, a joint transfer and
a joint burn, with thirteen rejections. The native action witness comes
from a TypeScript builder generated from the measured metadata. Replay
checks the encoded payload bytes, recovers the signers and runs the
mixed transactions in the VM. The separate lifecycle checks inspect
hashes, signatures, data, links, rejection records and node receipts.

### Reproduction

Use a full clone with the [source revision](source.rev) available.
Build `cellc` at [this compiler revision](compiler.rev) in a separate
CellScript checkout. The root compiler pin supplies the existing
Rust test harness and local node utilities. The program under test
is built with the separate compiler. The two pins serve different purposes.

Run these commands from the repository root with Node 22.18 or later
and the repository toolchains. Follow the root instructions to install
the reference build dependencies.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
export CELLC=/absolute/path/to/cellc
research/source-coordinate/replay.sh
```

The default mode checks the [receipt hashes](receipts.sha256), rebuilds
the programs, runs independent artifact verification and checks the
archived observations in a disposable source tree. To use an existing
reference build, set `REFERENCE_DIR` to the absolute path of the directory
that supplies the upstream binaries in `target/`.

For a new local trial, build CKB at [the node pin](../../node/ckb.rev)
as described in [the node driver](../../scripts/node.sh). Set
`CKB_BIN` to its absolute path and append `--fresh` to the replay command.
This starts a private integration chain and checks the new receipts
against the supplied binary. The script prints the output directory.
Fresh keys, deployment identities and transaction hashes may differ.

The archived node was CKB 0.207.0 at `f7fa44367`. The trial checks the
listed paths on a local node. Protocol equivalence, production deployment
and a complete SDK migration remain open.
