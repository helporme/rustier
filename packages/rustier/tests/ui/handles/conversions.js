//@ platform: wasm, wasm64, node
//@ run

import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const alias = input => rs`
  let value: JsValue = ${input};
  RsValueHandle::<Vec<u32>>::from_js(value)?.to_js(${env})
`

test('handles and BigInts can be created without conversion traits', () => {
  expect(rs`
    let env: JsEnv = ${env};
    let value = RsValueHandle::new(u128::MAX).into_value(env)?;
    let handle = value.into_rust_handle::<u128>().unwrap();
    Ok::<JsValue, JsCallError>(JsValue::bigint(env, handle.take().unwrap()))
  `).toBe((1n << 128n) - 1n)
})

test('re-exporting a typed handle shares its Rust allocation', () => {
  const original = rs`vec![41u32]`
  const exported = alias(original)
  rs`let items: &mut Vec<u32> = ${exported}; items.push(1);`

  expect(rs`let items: Vec<u32> = ${original}; items.into_iter().sum::<u32>()`).toBe(42)
  expect(rs`
    let value: JsValue = ${exported};
    value.as_rust_handle::<Vec<u32>>().is_some_and(|handle| handle.borrow().is_none())
  `).toBe(true)
})

test('FromJs rejects handles of the wrong type and never reads an unbranded pointer', () => {
  expect(() => alias(rs`vec![41i32]`)).toThrow('expected Rust handle')
  expect(() => alias({
    get [' __UNSAFE_ptr']() { throw new Error('unexpected pointer read') },
  })).toThrow('expected a registered Rust handle')
})
