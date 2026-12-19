//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run
//@ requires_resizable_wasm_memory

import { bench, describe } from 'vitest'
import { buffer, free, rs } from 'rustier'
import { timing } from '../../bench'

// Each fixture stays live and exclusively accessible until teardown. No calls
// back into JS while Rust holds a slice.
for (const size of [4, 1024, 128 * 1024]) {
  describe(`JsBuffer<u8> / ${size} bytes`, () => {
    let input
    const options = {
      ...timing,
      setup() { input = buffer('u8', size).fill(7) },
      teardown() { free(input) },
    }
    bench('Acquire', () => rs`
      let value: JsValue = ${input};
      value.to::<JsBuffer<u8>>().map(drop)
    `, options)
    bench('Length', () => rs`
      let value: JsValue = ${input};
      value.to::<JsBuffer<u8>>().map(|b| b.byte_len() as u32)
    `, options)
    bench('First byte', () => rs`
      let value: JsValue = ${input};
      let b = value.to::<JsBuffer<u8>>()?;
      Ok(unsafe { b.as_slice()[0] })
    `, options)
    bench('Sum borrowed', () => rs`
      let value: JsValue = ${input};
      let b = value.to::<JsBuffer<u8>>()?;
      let bytes = unsafe { b.as_slice() };
      Ok(bytes.iter().map(|&x| x as u32).sum::<u32>())
    `, options)
    bench('Copy and sum', () => rs`
      let value: JsValue = ${input};
      let b = value.to::<JsBuffer<u8>>()?;
      let bytes = std::hint::black_box(unsafe { b.as_slice() }.to_vec());
      Ok(bytes.iter().map(|&x| x as u32).sum::<u32>())
    `, options)
    bench('Invert in place', () => rs`
      let value: JsValue = ${input};
      let mut b = value.to::<JsBuffer<u8>>()?;
      for x in unsafe { b.as_mut_slice() } { *x = !*x; }
      Ok(())
    `, options)
    bench('Allocate and free', () => free(buffer('u8', size)), timing)
  })
}
