import { expect, test } from 'vitest'
import { rs } from 'rustier'

test('handles expose a read-only pointer and cannot be forged from JS', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`
  const read = (value: unknown) => rs`
    let message: &handy_crate::Message = ${value};
    message.0.to_owned()
  `

  expect(message.constructor.name).toBe('Rs')
  const pointer = message[' __UNSAFE_ptr']
  expect(typeof pointer).toBe('bigint')
  expect(Reflect.set(message, ' __UNSAFE_ptr', 0n)).toBe(false)
  expect(Reflect.deleteProperty(message, ' __UNSAFE_ptr')).toBe(false)
  expect(() => new message.constructor(0n)).toThrow(TypeError)

  for (const invalid of [0, 0n, null, undefined, {}, { ' __UNSAFE_ptr': pointer }, Object.create(Object.getPrototypeOf(message)), new Proxy(message, {})]) {
    expect(() => read(invalid)).toThrow(TypeError)
  }
  expect(read(message)).toBe('Hello')
})

test('wrong Rust types fail without consuming the handle', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`
  const error = 'Rust handle has an incompatible type: expected `alloc::vec::Vec<u32>`, but the handle contains `handy_crate::Message`'

  expect(() => rs`take::<Vec<u32>>(${message})`).toThrow('expected Rust handle for `alloc::vec::Vec<u32>`')
  expect(() => rs`let value: &Vec<u32> = ${message}; value.len() as u32`).toThrow(error)
  expect(() => rs`let value: &mut Vec<u32> = ${message}; value.clear();`).toThrow(error)
  expect(rs`let value: handy_crate::Message = take(${message})?; value.0.to_owned()`).toBe('Hello')
})

test('different generic arguments fail without consuming or mutating the handle', () => {
  const values = rs`vec![1, 2, 3].into_handle()`
  rs`Vec::<i32>::push(${values}, 4)`
  const error = 'Rust handle has an incompatible type: expected `alloc::vec::Vec<u32>`, but the handle contains `alloc::vec::Vec<i32>`'

  expect(() => rs`let values: &Vec<u32> = ${values}; values[3]`).toThrow(error)
  expect(() => rs`let values: &mut Vec<u32> = ${values}; values.clear();`).toThrow(error)
  expect(() => rs`take::<Vec<u32>>(${values})`).toThrow('expected Rust handle for `alloc::vec::Vec<u32>`')
  expect(rs`let values: Vec<i32> = take(${values})?; values.into_iter().sum::<i32>()`).toBe(10)
})
