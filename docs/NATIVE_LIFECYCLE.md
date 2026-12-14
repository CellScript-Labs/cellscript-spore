# A wallet can transfer both Spore Types atomically

The [native entry](../src/spore.cell) targets new issuances. The [signed trial](mixed.json) deploys the pinned Rust binary and this separate Type on a local CKB 0.207.0 chain. Alice mints two distinct 1,000 CKB Cells in separate transactions. A single signature then transfers both to Bob. Bob spends both in one burn and receives one untyped 2,000 CKB Cell. Each token keeps its own Type, identifier and exact content across transfer. No token changes deployment or gets reissued as the other token.

## Where the bytes go

| Transaction | Witness 0 | Witness 1 | Witness 2 |
| --- | --- | --- | --- |
| Rust mint | Wallet signature, 85 B | Original seal-first message, 281 B | Absent |
| Native mint | Wallet signature and native input_type in one WitnessArgs, 261 B | Absent | Absent |
| Joint transfer | Wallet signature, 85 B | Native input_type in WitnessArgs, 192 B | Original seal-first message, 326 B |
| Joint burn | Wallet signature, 85 B | Native input_type in WitnessArgs, 192 B | Original seal-first message, 245 B |

The native Type resolves its first group input to absolute index 1 in both joint transactions. Only a group with no inputs uses the first group output. For the native mint, the output and the funding input share index 0. The standard Lock permits a separate input_type field there. Its signer preserves that field and signs all witnesses in this one-owner group plus the extra message. This signing helper assumes that every input belongs to one standard Lock group.

Swapping the message and typed witness preserves the byte strings. Even after Alice signs that layout, the native Type rejects at input 1 with exit 25. Both [Recipe admissions](../research/mixed-bundle/) reject the corresponding placement. A wallet can report this conflict before signature collection. Moving a typed payload to an arbitrary free slot cannot change what the deployed program reads.

## Native request

The generated SDK encodes `apply_spore`. [Rust](../src/wire.rs) assembles the same request independently. The [node builder](../node/src/mixed.rs) requires byte equality before use. All offsets below are relative to the 172-byte entry inside `WitnessArgs.input_type`.

| Bytes | Meaning |
| --- | --- |
| 0–7 | `CSARGv1` and one zero byte |
| 8–39 | Complete Type Script hash, including any arguments after the ID |
| 40–43 | Little-endian u32 with 0 for mint, 1 for transfer or 2 for burn |
| 44–75 | First 32 bytes of Type arguments |
| 76–107 | Input Lock Script hash, zero at mint |
| 108–139 | Output Lock Script hash, zero at burn |
| 140–171 | Hash of the full minted data, zero otherwise |

The native protocol compares complete Script hashes under the CKB hash collision-resistance assumption. Wallets retain the exact Scripts to display the authorization and destination. The old action embeds serialized Scripts. Mint still hashes the first packed CellInput and the absolute output index as a little-endian u64. Transfer compares every data byte including compatible extension columns. Burn checks the immortal flag. Both paths use the same selected MIME, Cluster and Agent predicates. A [source check](../tests/replay.rs) compares the shared predicates against the frozen module to catch drift.

## Paired execution

The same fixture builder creates a reference transaction and an independently encoded native request. The test checks the original exit and the transaction and Type verdicts on each side. The [50 lifecycle cases](native-lifecycle.json) include 19 accepts. The [37 transfers](native-transfers.json) include 18 accepts. All 87 paired verdicts match. One of the 50 rejections has the same numeric exit. The [separate Failure ABI trial](../research/failure-abi/) retains the old error compatibility measurements.

Sixteen fixtures concern only the old message parser, including duplicate actions, field order, union tags, seals, unrelated actions and scanning across witnesses. They remain in the [103-case comparison](TRANSFERS.md). Six [native controls](native-transport.json) reject a changed marker, a short or overlong payload, a nonzero reserved digest, an unknown operation and the wrong slot. Neither set enters the 87. The full protocol, paid transfers, arbitrary MIME parameters and extensions remain outside this result.

| Selected Type metric | Rust | Co-Build | Native |
| --- | ---: | ---: | ---: |
| ELF bytes | 75,744 | 33,448 | 29,528 |
| Minimum code Cell CKB | 75,805 | 33,509 | 29,589 |
| Sum of 87 group cycles | 7,369,088 | 4,502,249 | 3,141,949 |
| Peak stack bytes | 2,560 | 5,680 | 10,640 |
| Peak touched bytes | 3,166,208 | 49,152 | 49,152 |
| Sum of packed transaction bytes | 82,562 | 82,562 | 73,631 |

The [compiler pin](../compiler.rev) applies to both translated programs. Each uses the same parser and selects a different public action.

## Signed verification

The [group replay](mixed-groups.json) reconstructs the deployment from the two ELF files, checks the funding edges, derives IDs, reconstructs witnesses and runs the four signed application transactions in CKB-VM. Each total equals the node dry run. The deployment and funding transaction is an input to this offline replay. Live tests additionally verify commitment, exact stored bytes, consumed inputs and new live Cells.

| Committed step | Wallet cycles | Original Type | Native Type | Total |
| --- | ---: | ---: | ---: | ---: |
| Original mint | 1,715,417 | 106,797 | — | 1,822,214 |
| Native mint | 1,728,624 | — | 40,139 | 1,768,763 |
| Joint transfer | 1,727,755 | 97,035 | 27,865 | 1,852,655 |
| Joint burn | 1,720,128 | 78,162 | 22,795 | 1,821,085 |

Thirteen negative dry runs retain their full transactions. They cover the mint digest, absent signature, stale signatures after either message changes, both re-signed recipient errors, target, sender, absent original action, swapped slots, content changes on either side and Alice attempting to spend Bob's assets. The [offline tests](../tests/support/mixed.rs) require the same failing group, code hash and exit. [Signature recovery](../node/src/receipts.rs) covers the successful public transactions and the negative controls.

Run [the repository checks](../README.md#reproduce) for the pinned reference, SDK, independent artifact checker, strict ProofPlan, VM comparisons and archived signatures. Run [the local node procedure](SIGNED_NODE.md) for fresh one-time keys. The default command also writes `mixed.json` and `mixed-groups.json` under the new run directory. The [development experiment](../research/mixed-bundle/) has a separate deployment and reproduction procedure.
