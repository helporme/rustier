//@ platform: wasm, wasm64, node
//@ run

import { expect, test } from 'vitest'
import { env, free, rs } from 'rustier'

test('bulk primitives read only the requested range without consulting length', () => {
  const input = new Proxy([0, 10, 20, 30, 0], {
    get(target, key) {
      if (!['1', '2', '3'].includes(key)) throw new Error(`unexpected read: ${String(key)}`)
      return target[key]
    },
  })
  expect(rs`
    let value: JsValue = ${input};
    let values = rustier::buffer::read_array::<u32>(&value, 1..4)?;
    rustier::buffer::write_array(${env}, values)
  `).toStrictEqual([10, 20, 30])
})

test('buffer ownership can round-trip without conversion traits', () => {
  const bytes = rs`
    let env: JsEnv = ${env};
    let value = vec![3u8, 7].to_js_buffer(env).into_value(env)?;
    let buffer = value.into_buffer::<u8>().unwrap();
    buffer.into_value(env)
  `
  try {
    expect(bytes).toStrictEqual(new Uint8Array([3, 7]))
  } finally {
    free(bytes)
  }
})

test('Rust constructs initialized buffers for every supported numeric kind', () => {
  const arrays = rs`
    fn make<T: rustier::JsBufferElement>(env: JsEnv, item: T) -> Result<JsValue, JsCallError> {
      rustier::JsBuffer::new_from_slice(env, &[item])?.to_js(env)
    }

    let env: JsEnv = ${env};
    js!(return [
      @{make(env, -128i8)?},
      @{make(env, 255u8)?},
      @{make(env, -32768i16)?},
      @{make(env, 65535u16)?},
      @{make(env, i32::MIN)?},
      @{make(env, 42u32)?},
      @{make(env, i64::MIN)?},
      @{make(env, u64::MAX)?},
      @{make(env, 1.5f32)?},
      @{make(env, f64::INFINITY)?},
    ])
  `
  try {
    expect(arrays).toStrictEqual([
      new Int8Array([-128]), new Uint8Array([255]),
      new Int16Array([-32768]), new Uint16Array([65535]),
      new Int32Array([-0x80000000]), new Uint32Array([42]),
      new BigInt64Array([-(1n << 63n)]), new BigUint64Array([(1n << 64n) - 1n]),
      new Float32Array([1.5]), new Float64Array([Infinity]),
    ])
  } finally {
    for (const array of arrays) free(array)
  }
})

test('round-trips numeric vectors as plain arrays and enforces each element type', () => {
  const convert = input => rs`
    type Numbers = (
      Vec<i8>, Vec<u8>, Vec<i16>, Vec<u16>, Vec<i32>, Vec<u32>, Vec<i64>, Vec<u64>, Vec<f32>, Vec<f64>
    );
    let input: JsValue = ${input};
    Numbers::from_js(input)?.to_js(${env})
  `
  const values = [
    [-128], [255], [-32768], [65535], [-0x80000000], [0xffffffff],
    [-(1n << 63n)], [(1n << 64n) - 1n], [-0, 1.5, Infinity, NaN], [Number.MAX_VALUE],
  ]
  expect(convert(values)).toStrictEqual(values)
  expect(() => convert(values.with(1, [256]))).toThrow('expected u8')
  expect(() => convert(values.with(6, [1n << 63n]))).toThrow('expected i64')
  expect(() => convert(values.with(7, [-1n]))).toThrow('expected u64')
  expect(() => convert(values.with(8, [Number.MAX_VALUE]))).toThrow('number outside f32 range')
  expect(() => convert(values.with(9, ['42']))).toThrow('expected f64')
})

test('numeric fixed arrays preserve length checks and element validation', () => {
  const convert = input => rs`
    let value: JsValue = ${input};
    <[i16; 3]>::from_js(value)?.to_js(${env})
  `
  expect(convert([-32768, 0, 32767])).toStrictEqual([-32768, 0, 32767])
  expect(() => convert([1, 2])).toThrow('expected array length 3, got 2')
  expect(() => convert([1, 2, 32768])).toThrow('expected i16')
  expect(() => convert(new Int16Array(3))).toThrow('expected an array')
})

test('small numeric arrays preserve JS number and bigint values', () => {
  expect(rs`
    let env: JsEnv = ${env};
    js!(return [
      @{[i64::MIN].to_js(env)?},
      @{[0u64, u64::MAX].to_js(env)?},
      @{vec![-0.0f32, f32::NAN, f32::INFINITY].to_js(env)?},
      @{[0u32, 1, 2, u32::MAX].to_js(env)?},
    ])
  `).toStrictEqual([[-(1n << 63n)], [0n, (1n << 64n) - 1n], [-0, NaN, Infinity], [0, 1, 2, 0xffffffff]])
})

test('numeric vector conversion handles a partial last chunk and getter errors', () => {
  const convert = input => rs`
    let value: JsValue = ${input};
    let items = Vec::<u32>::from_js(value)?;
    [items.len() as u32, items[0], items[items.len() - 2], items[items.len() - 1]].to_js(${env})
  `
  const length = 2 * (64 * 1024 / 4) + 1
  const values = Array.from({ length }, (_, i) => i)
  expect(convert(values)).toStrictEqual([length, 0, length - 2, length - 1])
  Object.defineProperty(values, length - 1, { get() { throw new Error('last element') } })
  expect(() => convert(values)).toThrow('last element')
  delete values[length - 1]
  expect(() => convert(values)).toThrow('expected u32')
  expect(() => convert(Array(0xffffffff))).toThrow('expected u32')
})

test('Rust releases empty buffers and rejects the wrong registered element type', () => {
  expect(rs`
    let env: JsEnv = ${env};
    let local = rustier::JsBuffer::<u32>::new(env, 0)?;
    let empty = local.is_empty();
    unsafe { local.free()? };

    let value = rustier::JsBuffer::<u32>::new(env, 0)?.to_js(env)?;
    let wrong = value.as_buffer::<i32>().is_none();
    let borrowed = value.as_buffer::<u32>().is_some_and(|buffer| buffer.is_empty());
    let buffer = rustier::JsBuffer::<u32>::from_js(value)?;
    let right = buffer.is_empty();
    unsafe { buffer.free()? };
    Ok::<bool, JsCallError>(empty && wrong && borrowed && right)
  `).toBe(true)
})

test('vector conversion survives Wasm memory growth from a reentrant getter', () => {
  const input = [10, 20]
  Object.defineProperty(input, '1', { get() {
    expect(rs`
      let bytes = vec![1u8; 8 * 1024 * 1024];
      std::hint::black_box(&bytes).len() as u32
    `).toBe(8 * 1024 * 1024)
    return 20
  } })
  expect(rs`
    let value: JsValue = ${input};
    Vec::<u32>::from_js(value)?.to_js(${env})
  `).toStrictEqual([10, 20])
})
