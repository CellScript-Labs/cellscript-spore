# Edition 2027 authoring migration

This directory freezes a separate comparison for spore. The original checkout and its signed history remain available at [the control revision](https://github.com/CellScript-Labs/cellscript-spore/tree/1331c2f3499f65299a60c92286ba21a1c2b760ab). The source in this directory targets authoring v16.

The parser passes a branded SourceView through private helpers. The creation and destruction fixture compares type arguments, data hashes, transaction lengths and exit codes. The two deployments have distinct code identities.

## Build evidence

The control uses compiler [`281689b63`](https://github.com/CellScript-Labs/CellScript/commit/281689b635185c3b939cc960f8def00fcff739cb) and the candidate uses [`18c3c0e67`](https://github.com/CellScript-Labs/CellScript/commit/18c3c0e67ca2eb4b05842046881e6c5d0d23927c). Both use the CKB profile and RISC-V ELF output. The comparison selected each action or lock explicitly, denied fail-closed executable features, checked strict ProofPlan soundness and ran the standalone artifact checker. The candidate covers 180 ProofPlan records with zero strict issues. EffectFacts matched for every selected entry. 2 of 3 ELF digests matched.

| Source | Entry | Control bytes | Candidate bytes | ProofPlan records | Identical ELF |
| --- | --- | ---: | ---: | ---: | --- |
| `src/main.cell` | action `verify` | 2368 | 2368 | 8 | yes |
| `src/native.cell` | action `apply_spore` | 28864 | 28864 | 78 | yes |
| `src/spore.cell` | action `verify` | 33304 | 33040 | 94 | no |

The [entry records](entries.json) include SHA-256 digests of the ELF, the selected structured effects and the runtime proof list. The latter two use compact JSON with sorted object keys. A missing proof list hashes as JSON null. Frame rows give the symbol and declared frame size in bytes. They cannot establish peak stack usage.

## Reproduction

Build the compiler at the exact commit in [compiler.rev](compiler.rev) with its pinned Rust toolchain and the required sibling CKB SDK checkout. Run these commands from this directory with Node 22 and an absolute path to the resulting binary.

```sh
export CELLC=/absolute/path/to/target/debug/cellc
node verify.mjs
```

The replay checks the candidate ELF digests, entry effects, proof digests and counts, metadata and interface versions, and independent artifact verification. Use [source.rev](source.rev) for the control checkout and the same entry coordinates with the control compiler. The strict issue counts in the archive come from the native compiler API. The CLI replay checks the emitted proof records and their digests.

## Paired VM execution

50 paired VM cases retained every exit code. Total group cycles changed by -2.62%. The largest observed stack changed from 5472 to 5472 bytes.

| Build | Sum of group cycles | Sum of instructions | Maximum observed stack, bytes | Maximum touched bytes |
| --- | ---: | ---: | ---: | ---: |
| Control | 2228946 | 622665 | 5472 | 49152 |
| Candidate | 2170576 | 594614 | 5472 | 45056 |

The sums include both success and rejection cases, without weighting. Touched pages include code, arguments and VM buffers. The [raw observations](vm.json) retain case identities and individual measurements. Different code hashes may also change transaction or witness bytes. No universal cost bound follows from this sample.

Run the original repository check procedure to prepare dependencies and any reference binaries. Set `OLD_CELLC` to the absolute path of the control compiler, keep `CELLC` set to the candidate and run `./vm.sh`. The script applies the [measurement changes](comparison.patch) only to an isolated archive and compares every observation with the frozen file. The source revision must be available in the local Git history.

## Evidence boundary

These checks cover only the listed entries and fixtures. A new package interface, claim contract, sidecar or compiler pin requires independent review even when the ELF matches. Resolve transaction OutPoints, read and write sets, and application identities before scheduling. Missing evidence requires serial execution. Production equivalence and deployment approval remain open.

## Signed node follow-up

[Local deployment and receipt replay](signed/) cover a separate run with the measured programs. The earlier VM comparison retains its original scope.
