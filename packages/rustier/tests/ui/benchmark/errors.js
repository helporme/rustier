//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

// Verify the intended failure once, not the cost of the assertion each time.
function failure(name, run, message) {
  assert.throws(run, message)
  bench(name, () => {
    try { run() } catch { return }
    throw new Error('Expected failure')
  }, timing)
}

bench('JS success', () => rs`js!(u32; return 42)`, timing)
failure('Rust Err', () => rs`Err("rejected".to_owned())`, /rejected/)
failure('JS exception', () => rs`js!(throw new Error("rejected"))`, /rejected/)
failure('Invalid primitive', () => rs`js!(u32; return -1)`, /expected u32/)
failure('Invalid field', () => rs`
  #[derive(Js)]
  struct Row { id: u32, count: u8 }
  js!(Row; return { id: 1, count: -1 }).map(drop)
`, /expected u8/)
const valid = Array(1024).fill(1)
const read = input => rs`let x: JsValue = ${input}; x.to::<Vec<u32>>().map(drop)`
bench('Valid array', () => read(valid), timing)
for (const index of [0, 3, 4, valid.length - 1]) {
  const input = valid.with(index, -1)
  failure(`Invalid element ${index}`, () => read(input), /expected u32/)
}
