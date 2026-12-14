# Checked Spore byte access on 0.40

**Fixed VM comparison passed.** The [candidate](src/spore.cell) uses the
[checked byte library](src/checked.cell) pinned to [1cc0aca7](https://github.com/CellScript-Labs/CellScript/commit/1cc0aca72963cfc32ae3f50d6d7341f0986e9873).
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

## Results

All 196 [paired cases](cost.json) matched their control verdicts.
The first build copied the mint identifier into a Hash and immediately
unpacked it. Comparing the original 32 bytes removed that copy. The
protocol reader fell from 33,088 to 33,032 ELF bytes. Its peak stack
fell by 64 bytes in each series. The 93 native measurements were unchanged.

| Series | Cases | Control cycles | Candidate cycles |
| --- | ---: | ---: | ---: |
| Lifecycle | 50 | 2,286,823 | 2,273,019 |
| Transfers | 53 | 3,057,111 | 3,056,688 |

The previous check also rejected 54 cases on instruction count alone.
Each used at most six additional instructions and saved at least three
cycles. ECALL counts were unchanged. The report preserves the individual
case indices for inspection.

## Reproduce

Prepare the pinned [reference programs](../../scripts/reference.sh) and
host dependencies as in the root instructions. Supply a complete Git
checkout containing [the compiler commit](compiler.rev), with Node 22
and TypeScript 5.9.3 on PATH. The second checkout supplies CKB Rust SDK v5.1.0.

```sh
./research/checked-bytes-v17/replay.sh ../CellScript ../ckb-sdk-rust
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
case index, including rejected paths. Group cycles, peak stack and touched
bytes are checked on each path. Each action has one deployment capacity
comparison and every observation must match its admitted image and size.
Instructions, ECALLs and ELF size explain changes in the measured costs.
Fresh signed node runs remain a separate step.
