//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench, describe } from 'vitest'
import { buffer, free, rs } from 'rustier'
import { timing } from '../../bench'

const add = (a, b) => rs`let x: u32 = ${a}; let y: u32 = ${b}; x + y`
for (const size of [1, 4, 16, 64, 256, 1024, 16384]) {
  const input = Array.from({ length: size }, (_, i) => i)
  describe(`Sum / ${size} integers`, () => {
    bench('JavaScript', () => {
      let sum = 0
      for (const x of input) sum += x
      return sum
    }, timing)
    bench('JS loop calling Rust', () => {
      let sum = 0
      for (const x of input) sum = add(sum, x)
      return sum
    }, timing)
    bench('Rust loop reading JS', () => rs`
      let array: JsValue = ${input};
      let n: u32 = ${size};
      let mut sum = 0u32;
      for i in 0..n { sum += js!(u32; return @{array.clone()}[@{i}])?; }
      Ok(sum)
    `, timing)
    const sum = () => rs`
      let values: Vec<u32> = ${input};
      values.iter().sum::<u32>()
    `
    const expected = size * (size - 1) / 2
    assert.equal(sum(), expected)
    bench('Array → Vec', sum, timing)
    bench('Array → Vec (explicit JsValue)', () => rs`
      let value: JsValue = ${input};
      Ok(value.to::<Vec<u32>>()?.iter().sum::<u32>())
    `, timing)
    let handle
    const borrow = () => rs`
      let values: &Vec<u32> = ${handle};
      values.iter().sum::<u32>()
    `
    bench('Preloaded Rust handle', borrow, {
      ...timing,
      setup() {
        handle = rs`let values: Vec<u32> = ${input}; values.into_handle()`
        assert.equal(borrow(), expected)
      },
      teardown() { rs`take::<Vec<u32>>(${handle}).map(drop)` },
    })
    if (rs`cfg!(not(target_family = "wasm"))` || 'toResizableBuffer' in WebAssembly.Memory.prototype) {
      let words
      bench('Preloaded buffer', () => rs`
        let b: JsBuffer<u32> = ${words};
        unsafe { b.as_slice() }.iter().sum::<u32>()
      `, {
        ...timing,
        setup() {
          words = buffer('u32', size)
          words.set(input)
        },
        teardown() { free(words) },
      })
    }
  })
}
