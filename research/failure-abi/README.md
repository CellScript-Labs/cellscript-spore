# 0.40 Failure ABI trial · Spore Type Script

The mapped Spore Type Script matched **103/103 verdicts and numeric exits** in the original paired corpus. All 58 rejections agreed, up from 1/58 on the historical translation. The original and substituted programs each passed 28/28 upstream tests selected by `tests::spore::`. Of these, 16 are expected-panic tests. The paired replay separately measures exact exits. The host used OpenSSL 3.6.3 because pinned `openssl-sys` 0.9.101 did not build against OpenSSL 4. Full MIME generality, extension execution, exotic cluster layouts and all combined-error orders remain outside this result.

This study contributes to [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143). The [source](source/) is a second, opt-in translation against the same upstream revision. It preserves the historical implementation at [the baseline](https://github.com/CellScript-Labs/cellscript-spore/tree/40976c598e1c3b7ca085967071cab70ba8608d8e). New work is [MIT](../../LICENSE). See the [upstream attribution and scope](../../NOTICE.md). The trials establish behavior on selected inputs only. Production equivalence remains unproven.

## What changed

The default guard collapsed errors for content mutation, recipient mismatch and malformed actions. The old signed burn control reported 38 for a wrong identifier where the original reported 12. Explicit preconditions now preserve the intended identity before a fixed-width read. A 32-byte fast path and an explicit bounded prefix comparison handle different argument lengths. The extra guards cost stack, bytes and cycles.

The ABI assigns signed nonzero exit bytes to module-local error names. An ordinary assertion, a failed predicate evaluation and a rejected external verifier remain distinct in compiler evidence. Runtime and business errors can share a byte, so a number alone cannot identify every cause. The first reached failure takes precedence. No new programmer-written effect declaration is involved.

## Three comparisons

1. The historical translation uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The project, upstream, VM and dependency pins are recorded in the [report](report.json), [manifest](../../Cargo.toml) and [dependency lock](../../Cargo.lock).
2. The unannotated source on `72c1bc7fa3f55c1218201bde1395682c7289fad6` produced the [control](control/) data. This compiler has the same Git tree as `5ee88b677`. Replaying the same source on `9cd120e5875083fdd4e9daf3d6c2de7211df37bd` reproduced the control rows byte for byte.
3. The [mapped results](candidate/) use the latter compiler and the edited source. They include the cost of protocol-specific preconditions. The numeric budgets and their timing are recorded [separately](BUDGETS.md).

| Corpus | Source | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| transfers | control | 26 | 27 | 2102531 | 768243 | 33520 | 9632 | 53248 |
| transfers | mapped | 26 | 27 | 2198331 | 892789 | 35408 | 10784 | 53248 |
| lifecycle | control | 19 | 31 | 1236361 | 997067 | 33520 | 9792 | 53248 |
| lifecycle | mapped | 19 | 31 | 1356947 | 1120430 | 35408 | 10896 | 53248 |

Cycle columns sum the observed group executions by outcome. Stack and touched bytes are maxima for the selected program. Touched pages are a memory proxy. They do not measure host RSS. Code-cell capacity, source and ELF digests, and original Rust costs are in the raw results and report. Each program uses its own deployment identity. Identical fixtures can require different script hashes, messages and signatures.

Transfer and lifecycle share a single 35,408-byte ELF. Its extra 1,888 bytes include distinct MIME and witness failures, explicit length preconditions and handling of extended Type args. Writing direct conditions saved 160 bytes relative to the initial mapped port. The remaining cycle and stack increases need further work. A smaller translated ELF than at the historical pin does not establish zero cost on the current compiler. The strict no-increase target for the mapped program was missed. The separate same-source comparison passed.

| Entry | Source lines | Assigned identities | Failure proofs | Total proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| spore | 431 → 518 | 24 | 59 | 109 → 177 | Unchanged |

Lines include comments and blanks. Assignment counts cover the selected executable. The harness compares the emitted catalogue, effect sets and proof counts to the report and requires zero strict issues. It calls the independent artifact checker on ELF, metadata, lowering record and source map. These checks validate the emitted contract within the admitted scope. They cannot derive the upstream program's intended error ordering.

## Signed execution

[Fresh receipts](signed.json) were collected on a disposable CKB 0.207.0 chain at [the project pin](../../node/ckb.rev). Both programs deployed and completed a signed mint, transfer and burn. Each leg rejected five Type Script controls with matching codes, including the wrong burn identifier at 12. Four outer Lock checks per leg also rejected with matching codes. The latter are signature controls. The [node patch](node.patch) removes historical exceptions for different error codes. The tests keep independent program identities and check the original numeric expectations. These controls stay outside the paired totals. Historical receipts remain untouched. No mainnet deployment was performed.

## Reproduce

Use a full Git clone containing the commit in [baseline.rev](baseline.rev) and the [project prerequisites](../../README.md#reproduce). The compiler in [compiler.rev](compiler.rev) was a local development commit at measurement time. A checkout containing that commit is required for live recompilation. The historical build and archived evidence tests run without that candidate. The scripts use isolated Cargo target directories to avoid reusing binaries from archived sources with older timestamps.

```bash
./scripts/prepare.sh
cargo test --locked --test failure_abi_evidence
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --control
./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate
```

The first replay compiles unannotated sources. The second uses the mapped source, runs the selected upstream tests and verifies the archived public node receipts. Both rebuild the original paired VM suites and compare full JSON output. The unrelated standalone predicate test runs in the ordinary project suite. The scripts use the pinned original programs from `./scripts/reference.sh`, building them when absent. Use `--control` with the control checkout for the earlier measurement. The default project CI checks the archived evidence, independently of access to the development compiler.

For fresh signed execution, set `CKB_BIN` to a trusted local executable built at the project pin. Set `TRIAL` to the directory printed by the candidate replay. The node client uses its original locked tooling dependencies.

```bash
./research/failure-abi/signed.sh "$TRIAL" --live
```

Fresh signatures and block hashes can differ. Compare committed status, deployment bindings, rejected groups, numeric codes and signature validity. Preserve the [witness policy](../../docs/WITNESS.md) when extending these controls.

## Limits

A parameter-relative lock read in matches_from or matches_to must resolve through the actual InputView or OutputView argument. Comparing effect strings before substitution produces false mismatches. Four such calls were checked in the selected artifact. Keep one versioned checked prefix-reading abstraction under consideration if additional protocols show the same cost. See the [feedback register](../../CELLSCRIPT_FEEDBACK.md) for the open compatibility and performance work.
