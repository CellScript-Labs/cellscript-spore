# Signed Spore lifecycle on an isolated CKB chain

The [live runner](../node/src/main.rs) creates an integration chain from [CKB 0.207.0 at f7fa4436](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea). It uses local listeners, dummy mining, zero fees and one-time keys generated in memory. The executable in the [saved run](signed.json) had SHA-256 `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. The chain uses its genesis secp256k1-blake160-sighash-all dep group. Test block rewards under always-success fund the deployment and the first owner.

With [the project prerequisites](../README.md#reproduce) and the pinned CKB source build dependencies, run the following from this checkout.

```bash
rustup toolchain install 1.95.0 --profile minimal
./scripts/node.sh
```

Alternatively set `CKB_BIN` to a trusted local executable built at the pin, as in the recorded run. The runner checks the source checkout, verifies the version and short revision string and records the executable digest. Each invocation writes a separate `target/devnet.*/signed.json`. Two local runs on fresh chains reproduced the verdicts. New signatures, funding inputs, hashes, identifiers and verification cycles vary.

## Transactions

For each program a funding transaction places code at output 0 and pays Alice at output 1. Alice spends that output, takes change and creates a 1,000 CKB Spore at output 1. The ID includes the absolute output index. Alice transfers the Spore to Bob, who burns it into a plain Cell under his own Lock. The Type uses `data2` and the local ELF data hash. Every successful transaction must commit. The runner checks transaction hashes, stored witnesses, live output data and spent inputs.

Each signed transaction has one input. Witness 0 contains a 65-byte recoverable signature in WitnessArgs.lock. Witness 1 contains a seal-first Co-Build message. The [signing procedure](https://docs.nervos.org/docs/how-tos/how-to-sign-a-tx) hashes the transaction hash followed by the zero-signature witness and the additional message, each prefixed by its little-endian u64 length.

| Committed step | Original dry-run cycles | CellScript dry-run cycles |
| --- | ---: | ---: |
| Mint | 1,834,260 | 1,824,205 |
| Transfer | 1,833,386 | 1,805,765 |
| Burn | 1,801,974 | 1,776,579 |

These are whole-transaction observations for one run, including different signatures and identifiers. Use the [group measurements](TRANSFERS.md) for controlled comparisons.

| Negative dry run | Failing group | Original exit | CellScript exit |
| --- | --- | ---: | ---: |
| Derive ID for output 0 | Output 1 Type | 63 | 5 |
| Wrong mint digest | Output 1 Type | 12 | 5 |
| Change last content byte | Input 0 Type | 61 | 5 |
| Mismatched receiver | Input 0 Type | 13 | 5 |
| Wrong burn ID | Input 0 Type | 12 | 38 |
| Missing signature on each of three operations | Input 0 Lock | −2 | −2 |
| Change the signed Action's script_info_hash | Input 0 Lock | −31 | −31 |

Changing that single byte leaves the transaction hash unchanged. Re-signing the changed message restores dry-run success. Only the original signed transfer is submitted. Every negative test checks the rejected script source, code hash and numeric exit.

The [offline test](../node/src/receipts.rs) puts each freshly built ELF back into the omitted deployment data field, recomputes eight transaction hashes, follows the outpoints, checks the Type IDs, payloads and Actions and recovers all six signers. It changes the extra witness in each saved transaction to verify that the original signature no longer authenticates the owner. CI verifies those records and negative diagnostics. Fresh node inclusion requires the live runner. This sample exercises no Cluster, external extension, public assets or production configuration.
