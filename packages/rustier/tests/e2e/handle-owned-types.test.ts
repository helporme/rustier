import { expect, test } from 'vitest'
import { rs } from 'rustier'

test('handles are distinct from converted values, including for primitives', () => {
  const number = rs`Rs::from(41u32)`
  rs`let n: &mut u32 = ${number}; *n += 1;`
  expect(rs`let n: &u32 = ${number}; *n`).toBe(42)
  expect(rs`take::<u32>(${number})`).toBe(42)
  expect(() => rs`take::<u32>(${number})`).toThrow(/moved/i)

  const handle = rs`vec![1u32, 2].into_handle()`
  const alias = rs`let h: Rs<Vec<u32>> = ${handle}; h`
  expect(() => rs`let v: Vec<u32> = ${handle}; v`).toThrow('expected an array')
  expect(rs`take::<Vec<u32>>(${alias})`).toStrictEqual([1, 2])
  expect(() => rs`take::<Vec<u32>>(${handle})`).toThrow(/moved/i)
})

test('owned enums, collections, tuples, arrays, and boxes can opt into handles', () => {
  const state = rs`handy_crate::State::Ready("ready".to_owned()).into_handle()`
  expect(rs`
    let state: &handy_crate::State = ${state};
    match state { handy_crate::State::Ready(text) => text.clone() }
  `).toBe('ready')

  const values = rs`Rs::from(vec![1u32, 2, 3])`
  rs`let values: &mut Vec<u32> = ${values}; values.push(4);`
  expect(rs`let values: Vec<u32> = take(${values})?; values.into_iter().sum::<u32>()`).toBe(10)
  expect(() => rs`let values: &Vec<u32> = ${values}; values.len() as u32`).toThrow(/moved/i)

  const tuple = rs`(42u32, "tuple".to_owned()).into_handle()`
  expect(rs`let value: &(u32, String) = ${tuple}; value.1.clone()`).toBe('tuple')
  const array = rs`[1u32, 2, 3].into_handle()`
  expect(rs`let value: &[u32; 3] = ${array}; value[1]`).toBe(2)
  const boxed = rs`Box::new(42u32).into_handle()`
  expect(rs`let value: Box<u32> = take(${boxed})?; *value`).toBe(42)
})

test('macro-local owned types can be returned as opaque handles', () => {
  const value = rs`struct Local(u32); Local(42).into_handle()`

  expect(value.constructor.name).toBe('Rs')
})

test('handle inputs preserve public type aliases without naming implementation types', () => {
  const counter = rs`std::sync::atomic::AtomicU32::new(41).into_handle()`

  expect(rs`
    let counter: &std::sync::atomic::AtomicU32 = ${counter};
    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
  `).toBe(41)
  expect(rs`
    let counter: std::sync::atomic::AtomicU32 = take(${counter})?;
    counter.into_inner()
  `).toBe(42)
})
