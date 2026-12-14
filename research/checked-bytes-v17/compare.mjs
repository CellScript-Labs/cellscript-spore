// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = process.argv[2]
const read = name => JSON.parse(readFileSync(join(dir, name + '.json')))
const all = read('pairs')
const admission = read('admission')
const result = {}
const images = new Map()
assert.equal(all.length, 196)
assert.equal(admission.length, 8)
for (const [kind, count] of Object.entries({
  lifecycle: 50, transfers: 53, 'native-lifecycle': 50, 'native-transfers': 37, 'native-transport': 6
})) {
  const rows = all.filter(row => row.kind === kind)
  const native = kind.startsWith('native-')
  const action = native ? 'apply_spore' : 'verify'
  assert.equal(rows.length, count)
  const increases = {}
  for (const [index, row] of rows.entries()) {
    assert.equal(row.index, index)
    assert.equal(row.before.packed, row.after.packed)
    assert.deepEqual(row.before.inputs, row.after.inputs)
    assert.equal(row.before.exit, row.after.exit)
    if (native) assert.equal(row.upstream, null)
    else {
      assert.equal(row.upstream.packed, row.after.packed)
      assert.deepEqual(row.upstream.inputs, row.after.inputs)
      assert.equal(row.upstream.exit, row.after.exit)
    }
    for (const side of ['before', 'after']) {
      const entries = admission.filter(item => item.name === action && item.side === side)
      assert.equal(entries.length, 2)
      for (const item of entries) {
        assert.equal(row[side].elf_sha256, item.elf)
        assert.equal(row[side].elf_bytes, item.bytes)
      }
    }
    // Every transaction still has to match the admitted image. Charge
    // a change in deployment capacity once for each distinct program.
    const pair = [row.before, row.after].map(r => [r.elf_sha256, r.elf_bytes, r.code_cell_shannons])
    if (images.has(action)) assert.deepEqual(pair, images.get(action))
    else {
      images.set(action, pair)
      for (const key of ['elf_bytes', 'code_cell_shannons']) {
        assert.ok([row.before[key], row.after[key]].every(n => Number.isSafeInteger(n) && n > 0))
        if (row.after[key] > row.before[key]) increases[key] = [index]
      }
    }
    for (const key of ['group_cycles', 'instructions', 'ecalls', 'stack_bytes', 'touched_bytes']) {
      assert.ok(Number.isSafeInteger(row.before[key]) && Number.isSafeInteger(row.after[key]))
      if (row.after[key] > row.before[key]) (increases[key] ??= []).push(index)
    }
  }
  const cost = side => ({
    cycles: rows.reduce((s, row) => s + row[side].group_cycles, 0),
    instructions: rows.reduce((s, row) => s + row[side].instructions, 0),
    ecalls: rows.reduce((s, row) => s + row[side].ecalls, 0),
    stack: Math.max(...rows.map(row => row[side].stack_bytes)),
    elf: rows[0][side].elf_bytes
  })
  result[kind] = { count, before: cost('before'), after: cost('after'), increases }
}
writeFileSync(join(dir, 'cost.json'), JSON.stringify(result, null, 2) + '\n')
console.log(result)
const limits = ['group_cycles', 'stack_bytes', 'touched_bytes', 'code_cell_shannons']
assert.ok(Object.values(result).every(group => limits.every(key => !group.increases[key])),
  'Review individual regressions in cost.json before adopting the new reader')
