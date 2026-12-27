//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench, describe } from 'vitest'
import { env, rs } from 'rustier'
import { timing } from '../../bench'

const vectors = [
  ['u8', 255, input => rs`
    let input: JsValue = ${input};
    input.to::<Vec<u8>>().map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    JsRef::from(${env}, vec![255u8; length as usize])
  `],
  ['u32', 4294967295, input => rs`
    let input: JsValue = ${input};
    input.to::<Vec<u32>>().map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    JsRef::from(${env}, vec![u32::MAX; length as usize])
  `],
  ['u64', (1n << 64n) - 1n, input => rs`
    let input: JsValue = ${input};
    input.to::<Vec<u64>>().map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    JsRef::from(${env}, vec![u64::MAX; length as usize])
  `],
  ['f32', 1.5, input => rs`
    let input: JsValue = ${input};
    input.to::<Vec<f32>>().map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    JsRef::from(${env}, vec![1.5f32; length as usize])
  `],
  ['f64', 1.5, input => rs`
    let input: JsValue = ${input};
    input.to::<Vec<f64>>().map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    JsRef::from(${env}, vec![1.5f64; length as usize])
  `],
]

for (const [kind, value, fromJs] of vectors) {
  const reads = []
  const input = new Proxy(Array(19).fill(value), {
    get(target, key) {
      if (key !== 'length') reads.push(key)
      return target[key]
    },
  })
  assert.equal(fromJs(input), 19)
  assert.deepEqual(reads, Array.from({ length: 19 }, (_, i) => String(i)))
  for (const index of [1, 2, 3, 4, 17]) {
    reads.length = 0
    input[index] = null
    assert.throws(() => fromJs(input), new RegExp(`expected ${kind}`))
    assert.deepEqual(reads, Array.from({ length: index + 1 }, (_, i) => String(i)))
    input[index] = value
  }
}

const lengths = process.env.RUSTIER_BENCH_EXTENDED
  ? [...Array.from({ length: 17 }, (_, i) => i), 64, 1024, 16 * 1024, 128 * 1024, 2 ** 20, 2 ** 22]
  : [0, 4, 17, 64, 1024, 16 * 1024, 128 * 1024]

for (const length of lengths) {
  describe(`JS array → Vec (${length} items)`, () => {
    for (const [kind, value, fromJs] of vectors) {
      const input = Array.from({ length }, () => value)
      bench(`Vec<${kind}>`, () => fromJs(input), timing)
    }
  })

  describe(`Build Vec → JS array (${length} items)`, () => {
    for (const [kind, , , toJs] of vectors) {
      bench(`Vec<${kind}>`, () => toJs(length), timing)
    }
  })
}
