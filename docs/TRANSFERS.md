# Paired Spore Type execution

The [single translated entry](../src/spore.cell) selects mint for 0 inputs and 1 output, transfer for 1 and 1, and burn for 1 and 0 in the executing Type group. It checks the Spore ID against the first 32 argument bytes, permits a suffix, and compares serialized owner Scripts with the corresponding action addresses. The owner Lock separately authorizes spending.

- **Mint** hashes the packed 44-byte first input, including raw since, and the absolute output index as eight little-endian bytes. It checks nonempty content and the output data hash. The shifted-output, nonzero-since and wrong-outpoint tests distinguish these fields.
- **Transfer** compares every data byte. Tests include a changed final byte at 4,096 content bytes, a changed cluster ID and changed compatible extension columns.
- **Burn** checks the sender and refuses an immortal Spore. The last unquoted `immortal=true` or `immortal=false` in the tested sequence determines the verdict.
- **Cluster mint** requires a recognized dependency, exact 32-byte ID and a compatible v1 or v2 Cluster without a required mutant. Paired Cluster or Agent Type cells authorize the action. The Lock proxy path requires the authority on both sides. A matching Agent dependency takes precedence over the Cluster owner. The three Cluster and two Agent code hashes are specific to the pinned [reference build](../scripts/upstream.sha256) and its frozen versions. Those programs remain separate.

## Protocol revision

Spore [9e577ea6](https://github.com/sporeprotocol/spore-contract/tree/9e577ea6b5f2fb9cbf555e9e86effcc037c78039) pins [Co-Build bdb0c745](https://github.com/cryptape/ckb-transaction-cobuild-poc/blob/bdb0c745a76c1aa349a0e881ad4ccdd4af286723/schemas/basic.mol). SighashAll stores the seal first. [8043262](https://github.com/cryptape/ckb-transaction-cobuild-poc/commit/8043262d2cf58a36412a1ce174e707f49fb09d7d) reversed these fields. The independent [Co-Build project](https://github.com/CellScript-Labs/cellscript-cobuild) follows the later revision. Both layouts share the same union tag. Feeding a message-first witness to the pinned Spore program returned 8. The translation also rejects it. A Recipe needs to check schema revision before sharing a witness.

The reader validates the complete layout before counting a message. Tests cover malformed tagged witnesses before and after a valid message, truncated headers, an invalid final Action, unrelated Actions, and a nonempty seal. A second well-formed message still counts even when it has zero matching Actions. There must be one message and one Action for this Script hash.

The [reference MIME parser](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/lib/utils/src/mime.rs) accepts broader strings than the translated ASCII tokens. Tests cover selected whitespace, quoted and unquoted parameters, JPEG, PNG, JSON, audio and compound types. Multipart mint uses the first boundary parameter and searches the serialized content Bytes field, including its length. Quotes remain part of the boundary. The direct search may cost more than the upstream KMP search on long or repetitive input. Leading whitespace on multipart mint, general UTF-8, relaxed subtype parsing, mutant extensions and associated payments are outside the supported subset.

## Reproduction

Run `./scripts/check.sh`. The [reference builder](../scripts/reference.sh) uses upstream Rust 1.74.0, its Cargo.lock, ckb-std 0.14.3, Molecule 0.7.5 and the default testnet frozen hashes. It builds in [Capsule order](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/capsule.toml) using native Cargo and the RISC-V IMAC target. Clang targets the standard RISC-V triple with explicit ISA and ABI. Rust remaps Cargo paths. The pinned libckblua.so feeds the upstream build scripts. No Lua code executes in these transactions. The reference is a local build with SHA-256 `e4d2cb5dd8718b579327f90ae4d617e8d40c8f942758ba07a273273827753ca0`. No deployed binary identity is claimed.

The [transfer harness](../tests/support/transfers.rs) and [lifecycle harness](../tests/support/lifecycle.rs) use the [same VM and memory definitions](EQUIVALENCE.md) as the first predicate. Each checks the original numeric exit, compares verdicts and transaction sizes, and freezes both records. The matching Action must name the executing Script hash, so dependencies, selectors and affected witness hashes differ. Always-success Locks isolate Type execution. The [signed test](SIGNED_NODE.md) adds separate ownership checks.

Run `./scripts/upstream.sh` for an independent integration check. The original release directory supplies all five contracts. The upstream loader then reads a debug directory containing the same four dependencies and only the translated Spore ELF. The upstream Rust test sources and lockfile are unchanged. The baseline has 49 passes and one ignored mainnet test. With the replacement, all 28 Spore tests pass, including multi-mint, multipart and Cluster or Agent authorization. Twelve tests expect success and 16 expect a panic. Use the differential harness to check specific rejected paths. On hosts where OpenSSL 4 is the default, point `OPENSSL_DIR` at an OpenSSL 3 installation for the pinned host dependencies.

## Results

| Phase | Accept / reject | Rust accept cycles | CellScript accept cycles | Rust reject cycles | CellScript reject cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Mint](lifecycle.json) | 14 / 23 | 1,705,382 | 1,015,637 | 1,776,035 | 810,784 |
| [Transfer](transfers.json) | 26 / 27 | 2,771,319 | 2,121,937 | 1,755,636 | 787,402 |
| [Burn](lifecycle.json) | 5 / 8 | 374,061 | 238,784 | 401,851 | 211,814 |
| All | 45 / 58 | 4,850,762 | 3,376,358 | 3,933,522 | 1,810,000 |

| Program | ELF bytes | Code Cell CKB | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: |
| Rust | 75,744 | 75,805 | 2,560 | 3,166,208 |
| CellScript | 36,312 | 36,373 | 10,752 | 53,248 |

The table sums group cycles by observed verdict. Stack and touched bytes are maxima over the 103 rows. The guest stack peak increased by 8,192 bytes. The reference contains additional extension behavior. Neither program has a worst-case bound from these measurements.

The ordinary mint used 103,641 versus 60,601 cycles, the 300-byte transfer 102,010 versus 75,317, the 4,096-byte transfer 178,559 versus 154,271, and the ordinary burn 73,647 versus 45,129. All 37 original transfer reference observations match [the previous snapshot](https://github.com/CellScript-Labs/cellscript-spore/blob/ef96e3229c898f132f1066183ce913ce3173066f/docs/transfers.json). The broader translated entry adds 8,323 cycles to the 300-byte transfer and increases ELF size from 8,504 to 36,312 bytes on the same compiler. The [first 27 cases](https://github.com/CellScript-Labs/cellscript-spore/blob/64c9406006efac9e8a77a9f29bdfc7bd33063e50/docs/transfers.json) retain the initial JPEG mismatch for comparison.

Nonblank source lines excluding full-line comments grew from 136 to 388. The [build](../src/main.rs) requires verified lowering calls for `__ckb_cell_data_equal` and `__ckb_hash_data_packed`. It also checks strict ProofPlan findings and the independent artifact checker. This evidence leaves Developer and Architect ProtocolBundle and Recipe acceptance open.

## C compiler control

The [first CI replay](https://github.com/CellScript-Labs/cellscript-spore/actions/runs/48956507293) reached the recorded-row comparison with different reference bytes. The [initial local observations](https://github.com/CellScript-Labs/cellscript-spore/blob/546a940f47fac4931d7919a40962d03edca1f0b8/docs/transfers.json) used system Clang 23.1.5. The reference now compiles C dependencies with Clang 19.1.7 from [Zig 0.14.1](https://ziglang.org/download/0.14.1/release-notes.html). [The installer](../scripts/zig.sh) checks the Linux x86-64 archive digest. [The wrapper](../scripts/riscv-clang) translates the target to freestanding RV64IMAC with LP64. The change preserved every input definition, transaction size, upstream verdict and CellScript observation. The new Rust costs and identities supersede the host-dependent measurements from the original commit. All fields remain subject to exact comparison.

The [second CI build](https://github.com/CellScript-Labs/cellscript-spore/actions/runs/48957381209) exposed a stale hash in the local incremental build. The upstream Cluster build script reads the Lua extension from outside the crate. Cargo retained an older generated constant after the C toolchain changed. A clean local target reproduced all five CI hashes. The builder now isolates the target by toolchain and [checks every intermediate ELF](../scripts/upstream.sha256). Against the [earlier incremental run](https://github.com/CellScript-Labs/cellscript-spore/blob/f33e294070b747dc2c0ad246853c0db846cde9db/docs/transfers.json) only the original ELF hash, derived Script hash and affected witness digests changed. Costs and verdicts remained identical.
