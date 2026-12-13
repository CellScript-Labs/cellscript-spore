# Local signing on authoring v16

[Two separate lifecycles](signed.json) cover mint, transfer and burn
under the original and translated Type, with nine rejections each.
[The mixed deployment](mixed.json) adds two mints, a joint transfer and
a joint burn, with thirteen rejections. The native action witness comes
from a TypeScript builder generated from the measured metadata. Replay
checks the encoded payload bytes, recovers the signers and runs the
mixed transactions in the VM. The separate lifecycle checks inspect
hashes, signatures, data, links, rejection records and node receipts.

## Reproduction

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
research/authoring-v16/signed/replay.sh
```

The default mode checks the [receipt hashes](receipts.sha256), rebuilds
the programs, runs independent artifact verification and checks the
archived observations in a disposable source tree. To use an existing
reference build, set `REFERENCE_DIR` to the absolute path of the directory
that supplies the upstream binaries in `target/`.

For a new local trial, build CKB at [the node pin](../../../node/ckb.rev)
as described in [the node driver](../../../scripts/node.sh). Set
`CKB_BIN` to its absolute path and append `--fresh` to the replay command.
This starts a private integration chain and checks the new receipts
against the supplied binary. The script prints the output directory.
Fresh keys, deployment identities and transaction hashes may differ.

The archived node was CKB 0.207.0 at `f7fa44367`. The trial checks the
listed paths on a local node. Protocol equivalence, production deployment
and a complete SDK migration remain open.
