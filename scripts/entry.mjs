// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { encodeEntryWitness, entryWitnessContracts } from '../target/native-sdk/src/index.ts'
const [target, op, id, sender, recipient, digest] = process.argv.slice(2)
const fields = [target, Number(op), id, sender, recipient, digest]
const [entry] = entryWitnessContracts.entries
assert.deepEqual(entry.params.map(p => p.name), ['target_hash', 'operation', 'spore_id', 'sender_hash', 'recipient_hash', 'content_hash'])
const encode = args => encodeEntryWitness('action', 'apply_spore', args)
const bytes = encode(fields)
assert.equal(bytes.length, 172)
assert.throws(() => encode(fields.slice(0, -1)))
assert.throws(() => encode([target.slice(0, -2), ...fields.slice(1)]))
assert.throws(() => encode([target, -1, ...fields.slice(2)]))
process.stdout.write(Buffer.from(bytes))
