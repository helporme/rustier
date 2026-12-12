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

test.each(['JavaScript', 'Rust'])('%s can release a transferred allocation with spare capacity', release => {
  const words = rs`
    let env: JsEnv = ${env};
    let mut values = Vec::with_capacity(64);
    values.extend([10u32, 20, 30]);
    let (ptr, len, capacity) = values.into_raw_parts();
    let allocation = unsafe { rustier::Allocation::from_raw_parts(ptr, len, capacity) };
    assert_eq!(allocation.capacity(), capacity);
    let buffer = rustier::JsBuffer::from_allocation(env, allocation)?;
    let value = buffer.to_js(env)?;
    assert_eq!(value.as_buffer::<u32>().unwrap().as_ptr(), ptr);
    Ok::<JsValue, JsCallError>(value)
  `
  try {
    expect(words).toStrictEqual(new Uint32Array([10, 20, 30]))
    if (!isWasm) expect(words.buffer.byteLength).toBe(words.byteLength)
    words[1] = 42
    const releaseInRust = release === 'Rust'
    expect(rs`
      let value: JsValue = ${words};
      let release_in_rust: bool = ${releaseInRust};
      let mut buffer = value.as_buffer::<u32>().unwrap();
      let slice = unsafe { buffer.as_mut_slice() };
      slice[2] += slice[1];
      let last = slice[2];
      if release_in_rust {
        unsafe { buffer.free()? };
      }
      Ok::<u32, JsCallError>(last)
    `).toBe(72)
    if (!releaseInRust) {
      expect(words[2]).toBe(72)
      free(words)
    }
    expect(rs`let value: JsValue = ${words}; value.as_buffer::<u32>().is_none()`).toBe(true)
  } finally {
    free(words)
  }
})

test('to_js_buffer reuses vector storage and boxes arrays and slices', () => {
  const views = rs`
    use rustier::ToJsBuffer;
    let env: JsEnv = ${env};
    let mut values = Vec::with_capacity(64);
    values.extend([10u32, 20, 30]);
    let ptr = values.as_ptr();
    let words = values.to_js_buffer(env);
    assert_eq!(words.as_ptr(), ptr);
    let bytes = [1u8, 2, 3];
    js!(return [
      @{words.to_js(env)?},
      @{bytes.to_js_buffer(env).to_js(env)?},
      @{bytes[1..].to_js_buffer(env).to_js(env)?},
    ])
  `
  try {
    expect(views).toStrictEqual([
      new Uint32Array([10, 20, 30]), new Uint8Array([1, 2, 3]), new Uint8Array([2, 3]),
    ])
  } finally {
    for (const view of views) free(view)
  }
})

test('transfers fresh, boxed and empty allocations', () => {
  const views = rs`
    let env: JsEnv = ${env};
    let mut fresh = rustier::Allocation::<u16>::new(3)?;
    fresh[1] = 7;
    let boxed = Box::<[u8]>::from([1, 2]);
    let ptr = boxed.as_ptr();
    let bytes = rustier::JsBuffer::from_allocation(env, rustier::Allocation::from(boxed))?;
    assert_eq!(bytes.as_ptr(), ptr);
    let empty = Vec::<u32>::with_capacity(8);
    let empty = rustier::JsBuffer::from_allocation(env, rustier::Allocation::from(empty))?;
    js!(return [
      @{rustier::JsBuffer::from_allocation(env, fresh)?.to_js(env)?},
      @{bytes.to_js(env)?},
      @{empty.to_js(env)?},
    ])
  `
  try {
    expect(views).toStrictEqual([new Uint16Array([0, 7, 0]), new Uint8Array([1, 2]), new Uint32Array(0)])
  } finally {
    for (const view of views) free(view)
  }
})

test('transfers a zero-capacity allocation', () => {
  const empty = rs`
    let env: JsEnv = ${env};
    let allocation = rustier::Allocation::<u16>::new(0)?;
    rustier::JsBuffer::from_allocation(env, allocation)?.to_js(env)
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
