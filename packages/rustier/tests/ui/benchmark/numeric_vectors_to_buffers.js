//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run
//@ requires_resizable_wasm_memory

import { bench, describe } from 'vitest'
import { buffer, env, free, rs } from 'rustier'
import { timing } from '../../bench'

// Each input stays live and unmodified throughout the timed loop.
const vectors = [
  ['u8', 255, input => rs`
    let input: JsValue = ${input};
    let buffer = input.to::<JsBuffer<u8>>().unwrap();
    std::hint::black_box(unsafe { buffer.as_slice() }.to_vec()).len() as u32
  `, length => rs`
    use rustier::ToJsBuffer;
    let env: JsEnv = ${env};
    let length: u32 = ${length};
    JsValue::from(env, vec![255u8; length as usize].to_js_buffer(env))
  `],
  ['u32', 4294967295, input => rs`
    let input: JsValue = ${input};
    let buffer = input.to::<JsBuffer<u32>>().unwrap();
    std::hint::black_box(unsafe { buffer.as_slice() }.to_vec()).len() as u32
  `, length => rs`
    use rustier::ToJsBuffer;
    let env: JsEnv = ${env};
    let length: u32 = ${length};
    JsValue::from(env, vec![u32::MAX; length as usize].to_js_buffer(env))
  `],
  ['u64', (1n << 64n) - 1n, input => rs`
    let input: JsValue = ${input};
    let buffer = input.to::<JsBuffer<u64>>().unwrap();
    std::hint::black_box(unsafe { buffer.as_slice() }.to_vec()).len() as u32
  `, length => rs`
    use rustier::ToJsBuffer;
    let env: JsEnv = ${env};
    let length: u32 = ${length};
    JsValue::from(env, vec![u64::MAX; length as usize].to_js_buffer(env))
  `],
  ['f32', 1.5, input => rs`
    let input: JsValue = ${input};
    let buffer = input.to::<JsBuffer<f32>>().unwrap();
    std::hint::black_box(unsafe { buffer.as_slice() }.to_vec()).len() as u32
  `, length => rs`
    use rustier::ToJsBuffer;
    let env: JsEnv = ${env};
    let length: u32 = ${length};
    JsValue::from(env, vec![1.5f32; length as usize].to_js_buffer(env))
  `],
]

for (const length of [0, 4, 64, 1024, 16 * 1024, 128 * 1024]) {
  describe(`JS buffer → Vec (${length} items)`, () => {
    for (const [kind, value, fromJs] of vectors) {
      let input
      bench(`Vec<${kind}>`, () => fromJs(input), {
        ...timing,
        setup() { input = buffer(kind, length).fill(value) },
        teardown() { free(input) },
      })
    }
  })

  describe(`Build Vec → JS buffer (${length} items)`, () => {
    for (const [kind, , , toJs] of vectors) {
      bench(`Vec<${kind}>`, () => free(toJs(length)), timing)
    }
  })
}
