//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench, describe } from 'vitest'
import { env, rs } from 'rustier'

const vectors = [
  ['u8', 255, input => rs`
    let input: JsValue = ${input};
    Vec::<u8>::from_js(input).map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    vec![255u8; length as usize].to_js(${env})
  `],
  ['u32', 4294967295, input => rs`
    let input: JsValue = ${input};
    Vec::<u32>::from_js(input).map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    vec![u32::MAX; length as usize].to_js(${env})
  `],
  ['u64', (1n << 64n) - 1n, input => rs`
    let input: JsValue = ${input};
    Vec::<u64>::from_js(input).map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    vec![u64::MAX; length as usize].to_js(${env})
  `],
  ['f32', 1.5, input => rs`
    let input: JsValue = ${input};
    Vec::<f32>::from_js(input).map(|values| std::hint::black_box(values).len() as u32)
  `, length => rs`
    let length: u32 = ${length};
    vec![1.5f32; length as usize].to_js(${env})
  `],
]

const lengths = process.env.RUSTIER_BENCH_EXTENDED
  ? [...Array.from({ length: 17 }, (_, i) => i), 64, 1024, 16 * 1024, 128 * 1024, 2 ** 20, 2 ** 22]
  : [0, 4, 64, 1024, 16 * 1024, 128 * 1024]

for (const length of lengths) {
  describe(`JS array → Vec (${length} items)`, () => {
    for (const [kind, value, fromJs] of vectors) {
      const input = Array.from({ length }, () => value)
      bench(`Vec<${kind}>`, () => fromJs(input))
    }
  })

  describe(`Build Vec → JS array (${length} items)`, () => {
    for (const [kind, , , toJs] of vectors) {
      bench(`Vec<${kind}>`, () => toJs(length))
    }
  })
}
