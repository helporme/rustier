//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

const checksum = points => rs`
  #[derive(Js)]
  struct Point { x: f64, y: f64 }
  let points: Vec<Point> = ${points};
  points.iter().map(|p| p.x + p.y).sum::<f64>()
`
const inner = Array.from({ length: 4096 }, () => ({ x: 2, y: 3 }))
const outer = Array.from({ length: 128 }, () => ({ x: 1, y: 1 }))
outer[64] = {
  x: 1,
  get y() { return checksum(inner) },
}
assert.equal(checksum(outer), 255 + 5 * inner.length)
assert.equal(checksum(outer), 255 + 5 * inner.length)
bench('Decode / reentrant record list', () => checksum(outer), timing)

const proxy = new Proxy({ x: 2, y: 3 }, {
  get() { throw new Error('unexpected get') },
})
const proxies = Array(16).fill(proxy)
assert.equal(checksum(proxies), 80)
bench('Decode / 16 proxy points', () => checksum(proxies), timing)
bench('Decode / plain points after proxies and getters', () => checksum(inner), timing)
