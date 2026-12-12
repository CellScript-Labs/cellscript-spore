# Paired Spore transfers

The [CellScript transfer](../src/transfer.cell) implements one Type group input and output with byte-identical SporeData. It checks the Molecule table, exact `text/plain` MIME, content length and optional cluster byte vector. The Co-Build Action must target the executing Type script. Its TransferSpore ID must match the 32-byte Type arguments. Both addresses must contain the actual serialized input and output Locks. The Type script checks the declared addresses. The input Lock is responsible for authorization.

## Protocol revision

Spore [9e577ea6](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) pins [Co-Build bdb0c745](https://github.com/cryptape/ckb-transaction-cobuild-poc/blob/bdb0c745a76c1aa349a0e881ad4ccdd4af286723/schemas/basic.mol). SighashAll stores the seal first. [8043262](https://github.com/cryptape/ckb-transaction-cobuild-poc/commit/8043262d2cf58a36412a1ce174e707f49fb09d7d) reversed these fields. The independent [Co-Build project](https://github.com/CellScript-Labs/cellscript-cobuild) follows the later revision. Both layouts share the same union tag. Feeding a message-first witness to the pinned Spore program returned 8. The translation also rejects it. A Recipe needs to check schema revision before sharing a witness.

The translation accepts a message at a later witness index, a nonempty seal and unrelated actions before or after the matching action. It rejects multiple matching actions. The implementation counts witnesses carrying the SighashAll tag before fully parsing the selected one. Upstream filters for valid layouts first. A malformed extra tagged witness can therefore have different semantics. Compatible extra SporeData columns, longer Script arguments, general MIME parsing, extensions, creation and destruction remain outside this subset.

## Reproduction

Run `./scripts/check.sh`. The [reference builder](../scripts/reference.sh) uses upstream Rust 1.74.0, its Cargo.lock, ckb-std 0.14.3, Molecule 0.7.5 and the default testnet frozen hashes. It builds in [Capsule order](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/capsule.toml) using native Cargo and the RISC-V IMAC target. Clang targets the standard RISC-V triple with explicit ISA and ABI. Rust remaps Cargo paths. The pinned libckblua.so feeds the upstream build scripts. No Lua code executes in these transactions. The reference is a local build with SHA-256 `e4d2cb5dd8718b579327f90ae4d617e8d40c8f942758ba07a273273827753ca0`. No deployed binary identity is claimed.

The [paired harness](../tests/support/transfers.rs) uses the [same VM and memory definitions](EQUIVALENCE.md) as the first experiment. It compares transaction sizes and freezes every [observation](transfers.json), including the original exit, each script hash and the hash of the complete witness vector. Changing the code dependency changes the identity the action must name. The harness re-encodes that field for each program. Always-success test Locks isolate the Type group.

## Results

Of 27 pairs, 26 agree on verdicts. The table includes 10 accepts and 16 rejections. The separate `DifferentMime` case uses `image/jpeg`. Rust accepted it and CellScript returned 5. It stays in the regression suite and is excluded from the totals. It prevents a general transfer equivalence claim.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 75744 | 75805 | 1110473 | 1097120 | 2464 | 3166208 |
| CellScript | 8024 | 8085 | 782285 | 417546 | 4816 | 20480 |

At 300 content bytes an ordinary transfer used 102,010 and 65,273 group cycles respectively. At 4,096 bytes the costs were 178,559 and 144,227. The translated stack peak is higher. The reference includes features outside the translation, so these measurements cannot isolate compiler efficiency.

The 118 nonblank, non-comment source lines produce 26 ProofPlan records with zero strict issues on compiler 1f465296. The test requires the verified lowering record to contain `__ckb_cell_data_equal`. It exercises a last-byte change even at 4,096 bytes and a changed cluster ID. Structural checker acceptance does not close the missing semantic cases. Signed transactions and both assurance modes remain outstanding.

## C compiler control

The [first CI replay](https://github.com/CellScript-Labs/cellscript-spore/actions/runs/48956507293) reached the recorded-row comparison with different reference bytes. The [initial local observations](https://github.com/CellScript-Labs/cellscript-spore/blob/546a940f47fac4931d7919a40962d03edca1f0b8/docs/transfers.json) used system Clang 23.1.5. The reference now compiles C dependencies with Clang 19.1.7 from [Zig 0.14.1](https://ziglang.org/download/0.14.1/release-notes.html). [The installer](../scripts/zig.sh) checks the Linux x86-64 archive digest. [The wrapper](../scripts/riscv-clang) translates the target to freestanding RV64IMAC with LP64. The change preserved every input definition, transaction size, upstream verdict and CellScript observation. The new Rust costs and identities supersede the host-dependent measurements from the original commit. All fields remain subject to exact comparison.

The [second CI build](https://github.com/CellScript-Labs/cellscript-spore/actions/runs/48957381209) exposed a stale hash in the local incremental build. The upstream Cluster build script reads the Lua extension from outside the crate. Cargo retained an older generated constant after the C toolchain changed. A clean local target reproduced all five CI hashes. The builder now isolates the target by toolchain and [checks every intermediate ELF](../scripts/upstream.sha256). Against the [earlier incremental run](https://github.com/CellScript-Labs/cellscript-spore/blob/f33e294070b747dc2c0ad246853c0db846cde9db/docs/transfers.json) only the original ELF hash, derived Script hash and affected witness digests changed. Costs and verdicts remained identical.
