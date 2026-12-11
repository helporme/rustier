//@ platform: wasm, wasm64, node
//@ run

import { expect, test } from 'vitest'
import { env, free, rs } from 'rustier'

test('Rust fills registered buffers for every supported numeric kind', () => {
  const arrays = rs`
    fn make<T: rustier::JsTypedArrayElement>(env: JsEnv, item: T) -> Result<JsValue, JsCallError> {
      let mut typed = env.new_typed_array::<T>(1)?;
      (unsafe { typed.as_mut_slice() })[0] = item;
      typed.to_js(env)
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

test('Rust releases empty buffers and rejects the wrong registered element type', () => {
  expect(rs`
    let env: JsEnv = ${env};
    let local = env.new_typed_array::<u32>(0)?;
    let empty = local.is_empty();
    unsafe { local.free()? };

    let value = env.new_typed_array::<u32>(0)?.to_js(env)?;
    let wrong = value.as_typed_array::<i32>().is_none();
    let borrowed = value.as_typed_array::<u32>().is_some_and(|array| array.is_empty());
    let typed = rustier::JsTypedArray::<u32>::from_js(value)?;
    let right = typed.is_empty();
    unsafe { typed.free()? };
    Ok::<bool, JsCallError>(empty && wrong && borrowed && right)
  `).toBe(true)
})

test('bulk conversion survives Wasm memory growth from a reentrant getter', () => {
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
