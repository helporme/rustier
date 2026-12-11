//@ platform: wasm, wasm64, node
//@ requires_resizable_wasm_memory
//@ run
//@ abi

import { bench } from 'vitest'
import { alloc, free, rs } from 'rustier'

let bytes

bench('borrow a live buffer and mutate one byte in Rust', () => rs`
  let value: JsValue = ${bytes};
  let mut array = rustier::JsTypedArray::<u8>::from_js(value).unwrap();
  let first = &mut unsafe { array.as_mut_slice() }[0];
  *first = first.wrapping_add(1);
`, {
  setup() { bytes = alloc('u8', 1024) },
  teardown() { free(bytes) },
})
