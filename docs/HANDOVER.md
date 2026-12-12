# Maintaining Spore

1. Start from a clean clone. Run `./scripts/check.sh` and `./scripts/upstream.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/sporeprotocol/spore-contract/blob/9e577ea6b5f2fb9cbf555e9e86effcc037c78039/contracts/spore/src/entry.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

Attach a matched transfer action to the exact Spore Type group and identify the owner Lock independently. A paid transfer must allocate the recipient, fee and extension payments without counting a shared output twice.

The [mixed transfer and burn](NATIVE_LIFECYCLE.md) and [two-mode bundle replay](../research/mixed-bundle/) cover a single wallet and two distinct Type deployments. A paid sale, fee allocation and independent counterparties remain additional work.

## Retesting a deployment change

Follow [the signed replay](SIGNED_NODE.md) for a fresh local run. Compare all five reference ELF hashes before updating Cluster or Agent identities. Check that the same witness layout is used by the builder and the Spore revision. Re-derive each mint ID after changing any input or output order. Confirm consent from both parties before any ownership change.
