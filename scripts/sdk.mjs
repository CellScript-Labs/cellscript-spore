// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {spawnSync} from 'node:child_process'
const json = path => JSON.parse(readFileSync(path, 'utf8'))
const m = json('target/artifacts/native.elf.meta.json')
const {params, effects} = m.actions[0]
assert.deepEqual(params.map(p => p.ty), ['Hash', 'u32', 'Hash', 'Hash', 'Hash', 'Hash'])
assert.ok(params.every(p => p.source === 'witness'))
assert.equal(effects.context_reads.length, 21)
assert.ok(effects.context_reads.some(r => r.source.kind === 'cell-dep' && r.access === 'type-script'))
assert.deepEqual(effects.lifecycle_ops, [])
assert.deepEqual(effects.process_ops, [])
const r = json('docs/mixed.json')
for (const [op, name, index] of [[0, 'native_mint', 0], [1, 'transfer', 1], [2, 'burn', 1]]) {
  const raw = Buffer.from(r[name].tx.witnesses[index].slice(2), 'hex')
  const start = raw.readUInt32LE(8)
  assert.equal(raw.readUInt32LE(start), 172)
  const payload = raw.subarray(start + 4, raw.readUInt32LE(12))
  assert.equal(payload.readUInt32LE(40), op)
  const field = start => '0x' + payload.subarray(start, start + 32).toString('hex')
  assert.equal(field(44), r.native_mint.tx.outputs[0].type.args)
  const result = spawnSync(process.execPath, ['scripts/entry.mjs', field(8), String(op), field(44), field(76), field(108), field(140)])
  assert.equal(result.status, 0, result.stderr.toString())
  assert.deepEqual(result.stdout, payload)
}
