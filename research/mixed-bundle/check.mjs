// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import * as developer from '../../target/mixed-review/developer-sdk/src/index.ts'
import * as architect from '../../target/mixed-review/architect-sdk/src/index.ts'
const json = path => JSON.parse(readFileSync(path, 'utf8'))
const report = json('research/mixed-bundle/mixed.json')
const meta = json('target/mixed-review/metadata.json')
assert.deepEqual(meta.actions[0].effects, json('target/artifacts/native.elf.meta.json').actions[0].effects)
assert.equal(meta.runtime.proof_plan.length, 78)
for (const [mode, sdk] of [['developer', developer], ['architect', architect]]) {
  for (const [name, slot, op, tx] of [
    ['transfer', 1, 1, report.transfer.tx],
    ['burn', 1, 2, report.burn.tx],
    ['misplaced', 2, 1, report.negative[9].tx]
  ]) {
    const doc = json(`target/mixed-review/${name}-${mode}.json`)
    const slots = doc.transaction.witnesses
    const data = Buffer.from(tx.witnesses[slot].slice(2), 'hex')
    const payload = data.subarray(data.readUInt32LE(8) + 4, data.readUInt32LE(12))
    const field = offset => '0x' + payload.subarray(offset, offset + 32).toString('hex')
    const id = report.native_mint.tx.outputs[0].type.args
    const args = [field(8), op, id, field(76), field(108), field(140)]
    const encoded = Buffer.from(sdk.encodeEntryWitness('action', 'apply_spore', args))
    assert.deepEqual(encoded, payload)
    assert.equal(slots[slot].input_type_bytes, '0x' + encoded.toString('hex'))
    assert.equal(slots[0].raw.bytes, tx.witnesses[0])
    assert.equal(slots[3 - slot].raw.bytes, tx.witnesses[3 - slot])
    const claim = doc.witnesses.find(c => c.field === 'input_type')
    assert.equal(claim.index, 1)
    assert.equal(claim.index === slot, name !== 'misplaced')
  }
}
