//@ platform: wasm, wasm64, node
//@ run
//@ requires_resizable_wasm_memory

import { expect, test } from 'vitest'
import { alloc, free, rs } from 'rustier'

const isWasm = rs`cfg!(target_family = "wasm")`

const recognizes = input => rs`
  let value: JsValue = ${input};
  rustier::JsTypedArray::<u8>::from_js(value).is_ok()
`

const readFirstByte = input => rs`
  let value: JsValue = ${input};
  let array = rustier::JsTypedArray::<u8>::from_js(value).unwrap();
  unsafe { array.as_slice()[0] }
`

test('JavaScript and Rust read and write the same bytes', () => {
  const bytes = alloc('u8', 4)
  try {
    expect([...bytes]).toEqual([0, 0, 0, 0])
    bytes.set([14, 21, 28, 35])
    expect(readFirstByte(bytes)).toBe(14)

    expect(rs`
      let value: JsValue = ${bytes};
      let mut array = rustier::JsTypedArray::<u8>::from_js(value).unwrap();
      let bytes = unsafe { array.as_mut_slice() };
      bytes[1] += bytes[2];
      bytes[1]
    `).toBe(49)
    expect([...bytes]).toEqual([14, 49, 28, 35])
  } finally {
    free(bytes)
  }
})

test.each([
  ['i8', Int8Array],
  ['u8', Uint8Array],
  ['i16', Int16Array],
  ['u16', Uint16Array],
  ['i32', Int32Array],
  ['u32', Uint32Array],
  ['i64', BigInt64Array],
  ['u64', BigUint64Array],
  ['f32', Float32Array],
  ['f64', Float64Array],
])('reports the %s element kind and byte length', (kind, Constructor) => {
  const array = alloc(kind, 3)
  try {
    expect(array).toBeInstanceOf(Constructor)
    expect(array.length).toBe(3)

    expect(rs`
      let value: JsValue = ${array};
      let kind: String = ${kind};
      fn byte_len<T: rustier::JsTypedArrayElement>(value: &JsValue) -> u32 {
        rustier::JsTypedArray::<T>::from_js(value.clone()).unwrap().byte_len() as u32
      }
      match kind.as_str() {
        "i8" => byte_len::<i8>(&value),
        "u8" => byte_len::<u8>(&value),
        "i16" => byte_len::<i16>(&value),
        "u16" => byte_len::<u16>(&value),
        "i32" => byte_len::<i32>(&value),
        "u32" => byte_len::<u32>(&value),
        "i64" => byte_len::<i64>(&value),
        "u64" => byte_len::<u64>(&value),
        "f32" => byte_len::<f32>(&value),
        "f64" => byte_len::<f64>(&value),
        _ => unreachable!(),
      }
    `).toBe(3 * Constructor.BYTES_PER_ELEMENT)
  } finally {
    free(array)
  }
})

test('accepts only the live registered array, not other views of its storage', () => {
  const bytes = alloc('u8', 4)
  try {
    expect(recognizes(bytes)).toBe(true)
    expect(recognizes(bytes.subarray(0))).toBe(false)
    expect(recognizes(new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.length))).toBe(false)
    expect(recognizes(new Uint8Array(4))).toBe(false)
    expect(recognizes(new Proxy(bytes, {}))).toBe(false)

    free(bytes)
    expect(recognizes(bytes)).toBe(false)
  } finally {
    free(bytes)
  }
})

test('produces an empty Rust slice for a zero-length allocation', () => {
  const empty = alloc('u16', 0)
  try {
    expect(empty.length).toBe(0)
    expect(rs`
      let value: JsValue = ${empty};
      let array = rustier::JsTypedArray::<u16>::from_js(value).unwrap();
      unsafe { array.as_slice().is_empty() }
    `).toBe(true)
  } finally {
    free(empty)
  }
})

test('rejects invalid element kinds and counts', () => {
  expect(() => alloc('bool', 4)).toThrow(TypeError)
  for (const count of [-1, 0.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    expect(() => alloc('u8', count)).toThrow(RangeError)
  }
})

test.runIf(!isWasm)('rejects a registered native array after its backing store is detached', () => {
  const bytes = alloc('u8', 4)
  try {
    structuredClone(bytes.buffer, { transfer: [bytes.buffer] })
    expect(bytes.byteLength).toBe(0)
    expect(recognizes(bytes)).toBe(false)
  } finally {
    free(bytes)
  }
})

test.runIf(isWasm)('keeps existing typed arrays usable after Wasm memory grows', () => {
  const bytes = alloc('u8', 4)
  try {
    bytes[0] = 42
    const previousSize = bytes.buffer.byteLength
    const large = alloc('u8', previousSize)
    try {
      expect(bytes.buffer).toBe(large.buffer)
      expect(bytes.buffer.byteLength).toBeGreaterThan(previousSize)
      expect(bytes.length).toBe(4)
      expect(readFirstByte(bytes)).toBe(42)
    } finally {
      free(large)
    }
  } finally {
    free(bytes)
  }
})
