// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
const json = path => JSON.parse(readFileSync(path))
const control = json(new URL('../mixed-bundle/evidence.json', import.meta.url))
const rows = json(new URL('evidence.json', import.meta.url))
const [dir] = process.argv.slice(2)
const elf = readFileSync(dir + '/receipt.elf')
assert.equal(elf.length, 28864)
assert.equal(createHash('sha256').update(elf).digest('hex'), 'a0290ea396b901a35902e51f053c1a359d3abfba55914235866ad9480c9aa480')
assert.equal(json(dir + '/metadata.json').runtime.proof_plan.length, 78)
assert.equal(rows.length, 3)
assert.equal(control.length, rows.length)
for (const [index, row] of rows.entries()) {
  const previous = control[index]
  if (index === 2) {
    assert.equal(row.step, 'misplaced')
    assert.equal(row.node_type_exit, 25)
    assert.equal(row.developer, 'witness 1 mixes raw and WitnessArgs claims')
    assert.equal(row.architect, row.developer)
    assert.match(row.signed_bytes_sha256, /^[0-9a-f]{64}$/)
    assert.notEqual(row.signed_bytes_sha256, previous.signed_bytes_sha256)
  } else {
    assert.equal(row.developer, 'compiled-source')
    assert.equal(row.architect, 'independent')
    assert.notEqual(row.transaction, previous.transaction)
    assert.notEqual(row.sha256, previous.sha256)
  }
  assert.deepEqual(Object.keys(row.recipe.actions), Object.keys(previous.recipe.actions))
  for (const field of Object.keys(previous)) {
    if (['recipe', 'sha256', 'transaction', 'signed_bytes_sha256'].includes(field)) continue
    assert.deepEqual(row[field], previous[field], row.step + '/' + field)
  }
}
console.log('Verified both assurance modes and the current executable across ' + rows.length + ' projections.')

const oldCases = json(new URL('../mixed-bundle/cases.json', import.meta.url))
const newCases = json(new URL('cases.json', import.meta.url))
assert.equal(oldCases.length, 93)
assert.equal(newCases.length, oldCases.length)
let changedWitnesses = 0
for (const [i, {suite, row, development: next}] of newCases.entries()) {
  const prior = oldCases[i]
  assert.deepEqual([suite, row], [prior.suite, prior.row])
  for (const key of ['exit', 'data_hash', 'tx_bytes', 'type_args']) {
    assert.deepEqual(next[key], prior.development[key], suite + '/' + row + '/' + key)
  }
  if (next.witnesses_sha256 !== prior.development.witnesses_sha256) changedWitnesses++
  assert.ok(next.group_cycles < prior.development.group_cycles)
}
assert.equal(changedWitnesses, 90)
function totals(cases) {
  const rows = cases.map(x => x.development)
  return [rows.reduce((sum, r) => sum + r.group_cycles, 0),
    Math.max(...rows.map(r => r.stack_bytes)), Math.max(...rows.map(r => r.touched_bytes))]
}
assert.deepEqual(totals(oldCases), [3038782, 14528, 49152])
assert.deepEqual(totals(newCases), [3033922, 10208, 45056])
