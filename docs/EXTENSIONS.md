# Lua registration and Spore execution

The [registration Type](../lua/src/main.cell) checks group shape, the first input and absolute output index, 32-byte or 40-byte arguments and immutable transfers. It rejects destruction. Creation calls an [isolated Lua evaluator](../scripts/lua.sh) on group output 0. The evaluator uses the pinned upstream loader and error conversion. Its loading context and instance buffer remain live through the last Lua call.

The [Spore Type](../token/src/main.cell) checks the original data envelope, MIME parameter list, duplicate IDs, immortality and the selected dependency. It reads the price at argument offset 32 on mint and compares the net capacity paid to the extension owner's Lock across all inputs and outputs. Trailing custom bytes after a complete price are accepted by this reader. Transfers and burns do not charge that fee.

The deployment binds the translated extension Type and the upstream Lua runtime separately. The Cluster, Proxy, Agent and Spore parents use the translated code hashes. The reference arm uses the pinned Rust hashes. The two deployments have different Script identities. Build and pin registration first, then Cluster, Proxy, Agent and Spore. The parent accepts only the specified registration identity.

## Control flow

A successful EXEC replaces the Spore process. In the reference implementation this makes the **first** listed extension decisive after the MIME parser has checked the entire list. The later Co-Build, multipart and Cluster checks cannot run after EXEC. [The tests](../tests/support/extensions.rs) exercise this behavior with no Co-Build witness. They also cover duplicate IDs across fields, one shannon short, a second unresolvable ID, Lua syntax errors, a missing program or library, shifted dependency indices and index 10. The single-byte argument convention yields exit 23 at index 10. This evidence describes the pinned behavior and makes no recommendation to rely on it for new authorization rules.

## Paired CKB-VM measurements

[All 45 pairs](extensions.json) match on exit, including 13 accepts and 32 refusals. A separate missing-evaluator control refuses registration. The eight registration creations include an extra 37-byte evaluator dependency even on early rejection. That accounts for all 296 additional transaction bytes. Witness vectors use four bytes and have no payload. The inputs are synthetic Script fixtures. Signed chain evidence covers the [ordinary token lifecycle](SIGNED_NODE.md) separately.

| Metric | Upstream | CellScript deployment |
| --- | ---: | ---: |
| Group cycles, sum | 23,030,293 | 22,747,107 |
| Group cycles, peak | 1,361,654 | 1,336,199 |
| Transaction bytes, sum | 29,500 | 29,796 |
| Transaction bytes, peak | 1,083 | 1,083 |
| Instructions, sum | 10,384,277 | 9,953,442 |
| Instructions, peak per call | 622,937 | 601,391 |
| ECALLs, sum | 848 | 1,751 |
| ECALLs, peak per call | 42 | 102 |
| Initial program peak stack bytes | 303,712 | 5,264 |
| Peak stack bytes across all generations | 303,712 | 303,712 |
| Peak touched bytes per generation | 3,166,208 | 1,163,264 |

Group cycles include the executed generation. Instruction and ECALL totals combine generations within each group. Stack and touched pages use the largest observed generation. These measurements are workload observations. Retain the executed code and library costs when comparing deployments.

| Code dependency | Bytes |
| --- | ---: |
| Original registration and execution program | 31,264 |
| Translated registration parent | 16,800 |
| Registration evaluator | 11,008 |
| Execution runtime, same pinned original program | 31,264 |
| Shared upstream libckblua.so | 267,432 |

Run the [reference build](../scripts/reference.sh), `cargo run --locked` and `cargo test --locked --test replay extensions::extension_lifecycles -- --exact`. The [upstream replay](../scripts/upstream.sh) builds both deployments in a fresh archive. The two Lua cases bind the evaluator for registration and the runtime for execution. All 49 active tests pass on each side and the original mainnet fixture stays ignored. Neither test suite establishes full MIME coverage or production equivalence.
