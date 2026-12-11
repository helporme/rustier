//@ platform: wasm, wasm64, node
//@ run
//@ requires_resizable_wasm_memory

import { expect, test } from 'vitest'
import { buffer, env, free, rs } from 'rustier'

const isWasm = rs`cfg!(target_family = "wasm")`

const recognizes = input => rs`
  let value: JsValue = ${input};
  value.as_buffer::<u8>().is_some()
`

const readFirstByte = input => rs`
  let value: JsValue = ${input};
  let buffer = rustier::JsBuffer::<u8>::from_js(value).unwrap();
  unsafe { buffer.as_slice()[0] }
`

test('JavaScript and Rust read and write the same bytes', () => {
  const bytes = buffer('u8', 4)
  try {
    expect([...bytes]).toEqual([0, 0, 0, 0])
    bytes.set([14, 21, 28, 35])
    expect(readFirstByte(bytes)).toBe(14)

    expect(rs`
      let value: JsValue = ${bytes};
      let mut buffer = rustier::JsBuffer::<u8>::from_js(value).unwrap();
      let bytes = unsafe { buffer.as_mut_slice() };
      bytes[1] += bytes[2];
      bytes[1]
    `).toBe(49)
    expect([...bytes]).toEqual([14, 49, 28, 35])
  } finally {
    free(bytes)
  }
})

test.each(['JavaScript', 'Rust'])('%s can release a view without freeing the borrowed memory', release => {
  const releaseInJs = release === 'JavaScript'
  let seen
  const visit = view => {
    seen = [view instanceof Uint32Array, ...view]
    view[1] = 42
    if (releaseInJs) free(view)
  }

  expect(rs`
    let env: JsEnv = ${env};
    let visit: JsValue = ${visit};
    let release_in_js: bool = ${releaseInJs};
    let mut backing = [10u32, 20];
    let ptr = backing.as_mut_ptr();
    let buffer = unsafe { rustier::JsBuffer::from_raw_parts(env, ptr, backing.len())? };
    let value = buffer.to_js(env)?;
    let imported = value.as_buffer::<u32>().unwrap();
    let same_ptr = imported.as_ptr() == ptr;

    js!(@{visit}(@{value.clone()}))?;
    if !release_in_js {
      unsafe { imported.free()? };
    }

    Ok::<bool, JsCallError>(same_ptr && value.as_buffer::<u32>().is_none() && backing == [10, 42])
  `).toBe(true)
  expect(seen).toEqual([true, 10, 20])
})

test('exposes an empty raw-parts buffer without requiring a pointer', () => {
  const empty = rs`
    let env: JsEnv = ${env};
    unsafe { rustier::JsBuffer::<u16>::from_raw_parts(env, std::ptr::null_mut(), 0)? }.to_js(env)
  `
  try {
    expect(empty).toStrictEqual(new Uint16Array(0))
  } finally {
    free(empty)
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
  const view = buffer(kind, 3)
  try {
    expect(view).toBeInstanceOf(Constructor)
    expect(view.length).toBe(3)

    expect(rs`
      let value: JsValue = ${view};
      let kind: String = ${kind};
      fn byte_len<T: rustier::JsBufferElement>(value: &JsValue) -> u32 {
        rustier::JsBuffer::<T>::from_js(value.clone()).unwrap().byte_len() as u32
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
    free(view)
  }
})

test('accepts only the live Rustier buffer, not other views of its storage', () => {
  const bytes = buffer('u8', 4)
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
  const empty = buffer('u16', 0)
  try {
    expect(empty.length).toBe(0)
    expect(rs`
      let value: JsValue = ${empty};
      let buffer = rustier::JsBuffer::<u16>::from_js(value).unwrap();
      unsafe { buffer.as_slice().is_empty() }
    `).toBe(true)
  } finally {
    free(empty)
  }
})

test('rejects invalid element kinds and counts', () => {
  expect(() => buffer('bool', 4)).toThrow(TypeError)
  for (const count of [-1, 0.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    expect(() => buffer('u8', count)).toThrow(RangeError)
  }
})

test.runIf(!isWasm)('rejects a native buffer after its backing store is detached', () => {
  const bytes = buffer('u8', 4)
  try {
    structuredClone(bytes.buffer, { transfer: [bytes.buffer] })
    expect(bytes.byteLength).toBe(0)
    expect(recognizes(bytes)).toBe(false)
  } finally {
    free(bytes)
  }
})

test.runIf(isWasm)('keeps existing buffers usable after Wasm memory grows', () => {
  const bytes = buffer('u8', 4)
  try {
    bytes[0] = 42
    const previousSize = bytes.buffer.byteLength
    const large = buffer('u8', previousSize)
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
