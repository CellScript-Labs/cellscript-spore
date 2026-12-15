# CellScript feedback · Spore

## Linked deployments on 0.40

The [Lua comparison](docs/EXTENSIONS.md) uses explicit verifier manifests, SourceView coordinates and independent checks. Keep parent and EXEC generation measurements separate. For these 45 paths the initial stack falls to 5,264 bytes but Lua still uses 303,712 bytes. Shared dependency identities link registration, Cluster, Proxy, Agent and Spore.

## Earlier default entries on 0.40 · 2026-12-14

[Both actions](src/spore.cell) use SourceView throughout data, MIME and multipart parsing. The boolean source wrappers and duplicate native parser are gone. The Co-Build action matches all 103 upstream verdicts, numeric exits and transaction sizes, including 58 rejections. The native request has its own wire format and covers 87 mapped business outcomes. The [live checks](docs/SIGNED_NODE.md) require the same five Type errors in both implementations.

Compared with the previous public build, the Co-Build ELF went from 36,312 to 33,448 bytes. Total selected group cycles went from 5,186,358 to 5,404,603. The maximum observed stack changed from 10,752 to 5,680 bytes. See [the phase totals](docs/TRANSFERS.md). Earlier experiments below use their own compiler pins.

## Authoring v16 · Migration evidence

50 paired VM cases retained every exit code. Total group cycles changed by -2.62%. The largest observed stack changed from 5472 to 5472 bytes. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Evidence boundary · High · Open

Run `./scripts/check.sh` on compiler `1f465296`. All 103 paired verdicts agree. The [original JPEG mismatch](https://github.com/CellScript-Labs/cellscript-spore/blob/64c9406006efac9e8a77a9f29bdfc7bd33063e50/docs/transfers.json) and the former tag-only witness count arose in the translation. The current tests include extra malformed witnesses, selected parameters, cluster membership and [signed node receipts](docs/SIGNED_NODE.md). Unrestricted MIME, required extensions, payments, and both bundle modes still need integration work. Record protocol implementation gaps separately from compiler behavior.

## Source evidence inside private helpers · Medium · Resolved on 0.40

The [original example](docs/ISSUE_SOURCE_EVIDENCE.md) reached E1016 at line 0 on `1f465296`. At [80a5738be](research/selector-diagnostics/), both group selectors reach the private helper. The reader occupies 1,760 bytes and the branch control occupies 1,872 bytes on the same compiler. Changing the selector with arithmetic highlights the expression. Passing a number on one edge highlights the parameter. All three translated entry digests still match. See [#128](https://github.com/CellScript-Labs/CellScript/issues/128).

## Native dependency warning · Low · Open

With Rust 1.97.1 and compiler `1f465296`, run `cargo check --locked --manifest-path node/Cargo.toml` after preparation. The compiler emits a deprecation warning for `digest.as_slice()` in `src/cli/commands.rs:1402` under the node lockfile. The build and offline replay succeed. Prefer a supported slice reference and include this feature set in a warning-free build check.

## Typed views and witness helpers · Medium · Documentation

On 1f465296, replace `witness::byte(source::input(position), start + i)` in `matches_from` with `witness::byte(a, start + i)` and run `cargo run --locked` after preparation. The typed InputView is rejected for this read, even though the optimizer unit example in `src/ir/optimize.rs` uses that shape. The generic diagnostic says a witness view is required. Explain the distinction between cell views and witness sources at the diagnostic site and test the optimized pattern through the full public frontend. The production of the fused Cell data equality helper is independently verified in this project.

## Co-Build schema pinning · High · Interoperability

On 1f465296 run the `ReorderedFields` case in [the paired test](tests/support/transfers.rs). The same SighashAll union ID identifies two upstream layouts. A caller assuming the current Co-Build layout gets Rust code 8 and CellScript code 5. [The older schema](docs/TRANSFERS.md#protocol-revision) is required here. A general bundle check could bind the Molecule schema digest in addition to the union discriminator. This is upstream drift. A compiler regression has not been established.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Historical exit inventory · All 103 checked on 0.40

Run `./scripts/check.sh` on `1f465296` and inspect the [transfer](docs/transfers.json) and [mint and burn](docs/lifecycle.json) records. The [single entry](src/spore.cell) matches all 103 verdicts. Numeric results differ on 57 of 58 rejections. `ClusterInvalid` returns 5 in both programs. Coinciding numbers alone cannot establish a shared business error. For example, `DuplicateInput` returns 68 upstream and 5 here. Use the verified failing location for SDK diagnostics. See the [earlier cross-project issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

Rows are one-based within their JSON file. The two `Mutated` transfers exercise different content sizes.

| Phase | Row | Fixture | Upstream exit | Translated exit |
| --- | ---: | --- | ---: | ---: |
| transfer | 6 | `DuplicateInput` | 68 | 5 |
| transfer | 7 | `DuplicateOutput` | 67 | 5 |
| transfer | 8 | `Mutated` | 61 | 5 |
| transfer | 9 | `Mutated` | 61 | 5 |
| transfer | 10 | `BadData` | 62 | 5 |
| transfer | 11 | `WrongId` | 12 | 38 |
| transfer | 12 | `WrongSender` | 13 | 5 |
| transfer | 13 | `WrongReceiver` | 13 | 5 |
| transfer | 14 | `OtherScript` | 10 | 5 |
| transfer | 15 | `DuplicateAction` | 10 | 5 |
| transfer | 16 | `NoMessage` | 8 | 5 |
| transfer | 17 | `WrongUnion` | 8 | 5 |
| transfer | 18 | `ReorderedFields` | 8 | 5 |
| transfer | 19 | `BadTable` | 8 | 5 |
| transfer | 20 | `ExtraMessage` | 8 | 5 |
| transfer | 25 | `ChangedCluster` | 61 | 5 |
| transfer | 33 | `NoSeparator` | 80 | 5 |
| transfer | 34 | `BadMain` | 81 | 5 |
| transfer | 35 | `EmptySubtype` | 80 | 5 |
| transfer | 36 | `NonUtf8` | 80 | 5 |
| transfer | 37 | `BadExtension` | 85 | 5 |
| transfer | 42 | `EmptyAlongside` | 8 | 5 |
| transfer | 43 | `WrongScriptAlongside` | 8 | 5 |
| transfer | 44 | `InvalidOnly` | 8 | 5 |
| transfer | 46 | `MutatedExtraColumn` | 61 | 5 |
| transfer | 51 | `MissingEquals` | 83 | 5 |
| transfer | 53 | `QuoteOpen` | 84 | 5 |
| mint | 6 | `WrongIndex` | 63 | 5 |
| mint | 7 | `WrongSince` | 63 | 5 |
| mint | 8 | `WrongOutpoint` | 63 | 5 |
| mint | 9 | `WrongId` | 12 | 5 |
| mint | 10 | `WrongDigest` | 12 | 5 |
| mint | 11 | `WrongRecipient` | 13 | 5 |
| mint | 12 | `MissingAction` | 8 | 5 |
| mint | 13 | `WrongOperation` | 11 | 5 |
| mint | 14 | `NoContent` | 66 | 5 |
| mint | 15 | `NoMedia` | 64 | 5 |
| mint | 16 | `BadMedia` | 80 | 5 |
| mint | 17 | `ClusterWithoutDep` | 6 | 5 |
| mint | 22 | `RequiresExtension` | 73 | 5 |
| mint | 23 | `WrongClusterCode` | 6 | 5 |
| mint | 24 | `WrongClusterId` | 6 | 5 |
| mint | 25 | `OwnerAbsent` | 7 | 5 |
| mint | 26 | `OwnerInputOnly` | 7 | 5 |
| mint | 27 | `OwnerOutputOnly` | 7 | 5 |
| mint | 29 | `AgentOverrides` | 7 | 5 |
| mint | 31 | `MissingBoundary` | 64 | 5 |
| mint | 33 | `MultipartWrong` | 69 | 5 |
| mint | 34 | `MultipartQuoted` | 69 | 5 |
| burn | 40 | `BurnWrongId` | 12 | 38 |
| burn | 41 | `BurnWrongAddress` | 13 | 5 |
| burn | 42 | `BurnWrongOperation` | 11 | 5 |
| burn | 43 | `BurnWithoutMessage` | 8 | 5 |
| burn | 44 | `ImmortalBurn` | 65 | 5 |
| burn | 47 | `LastTrue` | 65 | 5 |
| burn | 48 | `BadParameter` | 83 | 5 |
| burn | 49 | `BurnBadMedia` | 80 | 5 |

## Spore Type compiler comparison · Informational · 2026-12-12

[Reproduction, measurements and replay files](docs/development-040/README.md) cover 103 paired cases. Expected stable verdicts and bounded resource costs on identical sources. Compared with `1f465296`, both local development builds `3ebcd53b` and `5ee88b677` preserved every exit but changed the program and its costs. The two development executables match each other byte for byte. Both corpora use fewer cycles and a smaller program. The deployment identity and some witness digests change. Always bind the rebuilt Type script before comparing or signing those witnesses. The public fixtures remain pinned. Their exact cost snapshots reject the development output.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 6 application transactions and 12 slots, including 6 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/burned/tx/witnesses/1` in [the signed receipt](docs/signed.json). Expect the builder to preserve the original 245-byte payload. The extra slot carries the seal-first Co-Build envelope. The owner’s standard Lock signs the extra bytes.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 0 of 6 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 6 standard tables, 0 raw empty slots and 6 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 · Failure identities and propagation · High · Integrated for the paired corpus

[Failure ABI #143](https://github.com/CellScript-Labs/CellScript/issues/143) tracks the common compiler work. Reproduce with [the archived trial](research/failure-abi/README.md) and `./research/failure-abi/replay.sh "$CELLSCRIPT_CHECKOUT" --candidate`. Compare `1f465296`, unannotated `72c1bc7fa` and mapped `9cd120e58`. The mapped Spore Type Script matched **103/103 verdicts and numeric exits** in the original paired corpus. All 58 rejections agreed, up from 1/58 on the historical translation.

The default guard collapsed errors for content mutation, recipient mismatch and malformed actions. The old signed burn control reported 38 for a wrong identifier where the original reported 12. Explicit preconditions now preserve the intended identity before a fixed-width read. A 32-byte fast path and an explicit bounded prefix comparison handle different argument lengths. The extra guards cost stack, bytes and cycles.

**Cost and scope · Medium · Open.** Transfer and lifecycle share a single 35,408-byte ELF. Its extra 1,888 bytes include distinct MIME and witness failures, explicit length preconditions and handling of extended Type args. Writing direct conditions saved 160 bytes relative to the initial mapped port. The remaining cycle and stack increases need further work. A smaller translated ELF than at the historical pin does not establish zero cost on the current compiler. A parameter-relative lock read in matches_from or matches_to must resolve through the actual InputView or OutputView argument. Comparing effect strings before substitution produces false mismatches. Four such calls were checked in the selected artifact. Keep one versioned checked prefix-reading abstraction under consideration if additional protocols show the same cost. Keep [#85](https://github.com/CellScript-Labs/CellScript/issues/85) at three derived dimensions. Preserve [#88](https://github.com/CellScript-Labs/CellScript/issues/88) and test skipped failing operands and first-failure order under [#115](https://github.com/CellScript-Labs/CellScript/issues/115). The broader language issues retain their separate review criteria.

**Reproduction · Medium.** Cargo reused a mapped runner for an older git archive in a shared target directory. The unannotated DEX program then failed the candidate catalogue assertion. Every trial now isolates its build output and verifies the captured rows. On the compiler side, the schema 80 control still shipped schema 79 interface fixtures. Re-exporting the current identities on both compilers produced identical snapshots. The existing EffectFacts in all five interface vectors were unchanged. The two compilers also agreed on all eight stale scenario observations. Commit `788968d6f` synchronized those records with no change to any outcome or limit.

## Native issuance and deployed interoperability · 2026-12-13

**High for composition · Demonstrated on a development revision.** The public compiler `1f465296` and the [development build](research/mixed-bundle/compiler.rev) produce different ELF hashes. The public native Type has code data hash `0x94197d6b2687774a23b9aedd6b5f2f86b40bc58b77203653ddf4687cbe450937`. The development bundle produced `0x2aa1c12d2510e82f6f0c49758fc9805ec0ee1a213c9b8c8d63cda7d7b18445ec`. The exact deployment check stopped the attempted comparison. A fresh deployment and signatures let [both bundle modes](research/mixed-bundle/) reproduce 1,376 and 922 bytes. With the original action in the native slot, both reject a raw and WitnessArgs conflict and the node rejects at input 1. Preserve independent admission and original code Cells. Never attach regenerated metadata to the old deployment by assuming a stable source implies a stable artifact.

**Medium for verification · Open.** Run `cargo run --locked --example comparison` after setup. Repeat under the development pin with `CARGO_TARGET_DIR=target/mixed-cargo cargo run --locked --manifest-path research/mixed-bundle/Cargo.toml --example comparison` after the [bundle preparation](research/mixed-bundle/). The [two tiny actions](examples/comparison.rs) isolate the following boundary on both compilers.

| Witness and guard | ELF bytes | Strict report |
| --- | ---: | --- |
| `sender: Hash` with `sender == Hash::zero()` | 1,384 | Clean |
| `sender: ScriptHash` with `sender.0 == Hash::zero().0` | 1,416 | PP0150, fixed-byte-comparison |

The first Spore action with projected zero checks also failed strict mode. The accepted implementation reads full Lock hashes and compares Hash values directly. Investigate how the projected field retains a materialized source across IR, codegen and ProofPlan. Require executable zero and nonzero cases plus independent checking before accepting a broader projection. The strict failure alone does not show that the emitted comparison executes correctly.

**Medium for artifact reproducibility · Open.** In an isolated copy of the public project, append the `apply_spore` action to `src/spore.cell`. Use ScriptHash for the two Lock fields, projected zero checks as above and direct equality with `before.lock_hash` and `after.lock_hash`. Compile the existing `verify` selection. In this experiment it changed from 36,312 bytes and 84 records to 35,792 bytes and 89 records, SHA-256 `16fd1493f7cf12eda66733134dff5eca394ed9dc70035de3d06c2d10bfca568b`. The source of the selected action was unchanged. This is a whole-module identity sensitivity observation. The isolated [native module](https://github.com/CellScript-Labs/cellscript-spore/blob/bce8c9f0cef2b464ddf0bf84df3955bf9c323cc4/src/native.cell) preserves all original fixtures and the original ELF. Keep exact hash gates. Assess whether selection should isolate unrelated actions more tightly.

**Medium for stack cost · Open.** [Reproduce the development comparison](research/mixed-bundle/). Against public `1f465296`, the same native module saves 1,792 ELF bytes and 44,169 cycles across 87 cases. The 12 lifecycle rows at zero-based indices 17–22 and 24–29 grow from 14,496 to 14,528 observed stack bytes. A plain mint instead drops to 14,368. Track maxima as well as the common path. A small fixed request still shares an outer witness with other fields. Any buffer optimization must preserve the whole accepted layout and size bounds.

**Low for tooling · Reproduction note.** Putting the standalone comparison directly in `target` caused the file compiler to parse rejection fixtures in the nested development compiler tree under `target/mixed-deps`, failing on `bounded-quantifier-unbounded-reject.cell`. Each probe now uses an isolated module directory. Keep generated examples apart from dependency trees and document recursive source discovery. The upstream host suite requires OpenSSL 3 on this OpenSSL 4 host. This dependency restriction is separate from CellScript compilation.

## 0.40 deployment identity · high migration impact

Reproduce with [the signed replay](research/current/) at `b52e7e278`. The previous signed records bind a different executable. Keep their deployment identities and issue fresh signatures for the new deployment. The VM comparison covers 87 lifecycle and transfer cases and six transport controls. The entry and wallet slots remain independent. A different executable identity still requires a new deployment.

## Compiler 6c5ba6294 · checked branch fusion

The native action and translated Type each shrink by 72 ELF bytes.
The [new signed study](research/fused-conditions/) reproduces the
earlier proof and effect digests, with 13 commits including setup and
31 matching refusals. Changed ELFs require fresh deployment identities
and signatures. Retain the separate program and receipt manifests.

## Source coordinate transport · 48f9aa41b

[The new signed replay](research/source-coordinate/) reduces the translated
Type by a further 16 bytes and retains the original rejection codes.
The joint transfer and burn now have both compiled-source and independent
bundle checks on these exact signatures. The SDK comparison covers the
native participant. A caller still needs to review all external groups.

## Checked Type prefixes and Co-Build projections · P2 · #149, #150

A Spore ID can carry trailing arguments. A cluster ID must consume the entire
field. At the [control revision](research/checked-bytes-v17/source.rev)
this distinction still required the serialized Script header size in four
places. Co-Build also widened 32-bit offsets to compare them to the witness
extent. A direct projection followed by widening could introduce a redundant
checked conversion. The [candidate](research/checked-bytes-v17/) moves the
Script boundary into the shared module and uses the fixed prefix layouts
with directly widened projections. The original error identities, suffix
cases, complete transaction bytes and per-path costs await paired replay.
