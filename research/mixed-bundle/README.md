# A native Type can share a signed transfer with deployed Spore

This optional study uses a [development compiler](compiler.rev) and a [pinned CKB SDK](sdk.rev). The development compiler produces different machine code for the same [native source](../../src/native.cell). Its deployment has its own funding inputs, identifiers, owners and signatures. The [public experiment](../../docs/NATIVE_LIFECYCLE.md) remains reproducible independently.

| Build | ELF SHA-256 | Bytes | ProofPlan records | Strict issues |
| --- | --- | ---: | ---: | ---: |
| Public | `649f2d91ec6ddcb361149246dd2ebb416218c419b653221a2effcf797fa7ed7d` | 30,800 | 62 | 0 |
| Development | `e955ecb0e0ae5270433afbdb3ea23a4977d44c1754b3f12674850ff8ceb3845c` | 29,008 | 78 | 0 |

The development bundle binds the exact new ELF to deployment output 1. [The Recipe](src/main.rs) resolves two input outpoints from separate mints, binds the original and native roles in order and retains the external signature and seal-first action as whole raw slots. The native entry consumes `input_type` at position 1. Both generated builders [re-encode the typed payload](check.mjs). The SDK test compares the entire action EffectFacts object between builds. Its 21 context reads include Type access on CellDeps from the Cluster helper. Lifecycle and process operations are empty. These facts alone cannot establish authorization or conservation.

| [Receipt](mixed.json) | Developer with compiled source | Architect with independent checking |
| --- | --- | --- |
| Joint transfer | 1,376 signed bytes equal | 1,376 signed bytes equal |
| Joint burn | 922 signed bytes equal | 922 signed bytes equal |
| Bind the native entry to the original port | Both actions rejected | Both actions rejected |
| Swap witnesses 1 and 2 and re-sign | Conflict at slot 1 | Conflict at slot 1 |

The [admission results](evidence.json) include the signed byte digests. The materializers also reject exchanging assurance reports or using the independent digest for compiled-source reconstruction. The native artifact is the only admitted CellScript program. The packing claims describe already supplied bytes. They grant no authority over a wallet key. The original Type and the standard Lock are external programs. [The VM replay](../../tests/support/mixed.rs) executes those programs and the native Type on the actual inputs. It checks all four signed application commits and 13 negative transactions. The [group ledger](groups.json) accounts for every cycle. The shifted placement failed with exit 25 in the native Type during a local node dry run.

For the [93 fixture observations](cases.json), `suite` and zero-based `row` index the public [lifecycle](../../docs/native-lifecycle.json), [transfer](../../docs/native-transfers.json) and [format](../../docs/native-transport.json) files. The development build preserves exits and transaction sizes in all cases. The [87 paired cases](../../docs/NATIVE_LIFECYCLE.md#paired-execution) use 44,169 fewer cycles in total. Twelve Cluster cases each use 32 additional stack bytes. The other six cases test only the native wire contract.

## Reproduce

The development revision may be unavailable in a public clone. Use a checkout containing each Git object. The replay extracts both pins, builds in a separate directory, verifies the two assurance modes and replays the archived VM evidence with the repository's normal harness. The public check uses only the public compiler.

```bash
./scripts/check.sh
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

To generate a separate fresh run after that replay, use the [pinned local node](../../docs/SIGNED_NODE.md) and set `CKB_BIN` to its local executable. The transaction builder cross-checks the request against the public SDK. Both development SDKs independently re-encode the archived transfer and burn. New signatures change the bytes, so the frozen bundle comparison always uses its own deployment.

```bash
./scripts/prepare.sh --node
export RUN_DIR=$(mktemp -d "$PWD/target/devnet.XXXXXXXX")
cargo run --locked --manifest-path node/Cargo.toml -- bundle
SPORE_RECEIPTS="$RUN_DIR/mixed.json" cargo test --locked --test replay mixed::development -- --ignored --exact
cp target/mixed-review/groups.json "$RUN_DIR/groups.json"
```

The admission helpers adapt the MIT [Co-Build study](https://github.com/CellScript-Labs/cellscript-cobuild/tree/b6193d6cbd96a90a421d0d40a0239efa633f5a27/research/mixed-bundle). The pinned upstream contracts and compiler retain their own notices.
