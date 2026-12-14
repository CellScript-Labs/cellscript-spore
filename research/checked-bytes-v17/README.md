# Checked Spore byte access on 0.40

**Pending execution.** The [candidate](src/spore.cell) uses the
[checked byte library](src/checked.cell) pinned to [ecdb980f](https://github.com/CellScript-Labs/CellScript/commit/ecdb980f6aa275bb1df6ba03a6d614eec483c67f).
The [previous deployment](../checked-v17/) retains its original evidence.
Neither its ELF hash nor its signed receipts establish this candidate.

## Protocol boundaries

* Spore IDs consume a 32-byte Type argument prefix. Suffix bytes are
  allowed. Cluster and agent matches still require exactly 32 bytes,
  followed by the original code and authority checks.
* The absolute witness coordinate travels through `locate` as a
  `SourceView`. Its 20-byte union and seal prefix and 84-byte action
  prefix use the existing Molecule encoding. Only the fields needed by
  the current check are read. The action info hash occupies space but
  does not select the Type. The selected Script hash starts at byte 48.
* The variable-length action table still checks all entries including
  those after a match. An invalid envelope, a valid message with no
  unique match and a duplicate message retain distinct outcomes. Native
  CSARG encoding and the original Co-Build encoding remain separate.

## Reproduce

Prepare the pinned [reference programs](../../scripts/reference.sh) and
host dependencies as in the root instructions. Supply a complete Git
checkout containing [the compiler commit](compiler.rev), with Node 22
and TypeScript 5.9.3 on PATH.

```sh
./research/checked-bytes-v17/replay.sh ../CellScript
```

The driver builds the pinned compiler once. It compiles both sides from
source, verifies the source, lowering and ELF independently, generates
both SDKs and compares Failure ABI identities and effect summaries. The
archived [host](source.rev) uses its own locked Rust dependencies.

The VM comparison has 50 mint and burn cases and 53 transfers in the
original format. It requires identical packed transactions, resolved inputs and
numeric exits for upstream, the old reader and the candidate. A separate
comparison uses 87 native business cases and six transport rejections.
The observer checks the loaded ELF SHA-256 on every run.

The VM contexts deliberately share a synthetic Type identity, code
OutPoint, input coordinates and dependency coordinates. Each resolves
its own program. No such identity is used on a live chain. The deployment
cost field models a separate code Cell with a 20-byte Lock argument as in
the existing harness. It excludes the synthetic identity.

The driver writes admission, paired transaction and cost records under
`target/checked-bytes.*`. The cost comparison reports each increase by
case index, including rejected paths. Any increase in cycles, instructions, ECALLs,
peak stack, touched bytes, ELF size or deployment capacity fails that
comparison. Fresh signed node runs remain a separate step.
