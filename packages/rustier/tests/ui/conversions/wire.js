//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { expect, test } from 'vitest'
import { rs } from 'rustier'

test('flat, pointer and heap-backed calls agree on field order and array lengths', () => {
  const result = rs`
    #[derive(Js)]
    struct Row<const N: usize> { prefix: u8, data: [u32; N] }
    let a = js!(Row<15>; return @{Row { prefix: 1, data: [u32::MAX; 15] }})?;
    let b = js!(Row<16>; return @{Row { prefix: 2, data: [17u32; 16] }})?;
    let c = js!(Row<128>; return @{Row { prefix: 3, data: [42u32; 128] }})?;
    js!(return [@{a}, @{b}, @{c}])
  `
  expect(result).toStrictEqual([
    { prefix: 1, data: Array(15).fill(0xffffffff) },
    { prefix: 2, data: Array(16).fill(17) },
    { prefix: 3, data: Array(128).fill(42) },
  ])
})

test('owned descriptors survive reentry and leave only ordinary JS data behind', () => {
  const token = {}
  const reenter = () => rs`js!(return 1)`
  const value = rs`
    #[derive(Js)]
    struct Row { title: String, data: Vec<u32>, tokens: Vec<JsValue> }
    let token: JsValue = ${token};
    let reenter: JsValue = ${reenter};
    let row = Row {
      title: "🌱".into(), data: (0..4096).collect(),
      tokens: vec![token; 8],
    };
    js!(const row = @{row}; @{reenter}(); return row)
  `
  expect(value.title).toBe('🌱')
  expect(value.tokens).toHaveLength(8)
  for (const item of value.tokens) expect(item).toBe(token)
  expect(Array.isArray(value.data)).toBe(true)
  expect(value.data).toStrictEqual(Array.from({ length: 4096 }, (_, i) => i))
})

test('nested owners survive until the call and are cleaned up on errors', () => {
  const token = {}
  const run = fail => rs`
    let token: JsValue = ${token};
    let fail: bool = ${fail};
    let rows = (0..16u32).map(|i| {
      let mut data = Vec::with_capacity(64);
      data.push(i);
      (format!("row {i}"), data, token.clone())
    }).collect::<Vec<_>>();
    js!(
      const rows = @{rows};
      if (@{fail}) throw new Error("failed after decoding");
      return rows;
    )
  `
  expect(() => run(true)).toThrow('failed after decoding')
  const rows = run(false)
  expect(rows).toHaveLength(16)
  rows.forEach(([text, data, handle], i) => {
    expect(text).toBe(`row ${i}`)
    expect(data).toEqual([i])
    expect(handle).toBe(token)
  })
})

test('a failed result conversion cannot leak a partial write into the next call', () => {
  const read = input => rs`
    #[derive(Js)]
    struct Reply { first: i16, last: u8 }
    let input: JsValue = ${input};
    let value = js!(Reply; return @{input})?;
    Ok(value.first as i32 + value.last as i32)
  `
  expect(() => read({ first: 1, get last() { throw new Error('stop') } })).toThrow('stop')
  expect(() => read({ first: 2, last: -1 })).toThrow('expected u8')
  expect(read({ first: -42, last: 43 })).toBe(1)
})

test('typed results preserve the full integer width and one Unicode scalar', () => {
  const echo = input => rs`
    type Row = (i64, u64, i128, u128, isize, usize, char);
    let input: JsValue = ${input};
    let row = js!(Row; return @{input})?;
    js!(return @{row})
  `
  const bits = BigInt(rs`usize::BITS`)
  const row = [-(1n << 63n), (1n << 64n) - 1n, -(1n << 127n), (1n << 128n) - 1n,
    -(1n << (bits - 1n)), (1n << bits) - 1n, '🌱']
  expect(echo(row)).toStrictEqual(row)
  expect(() => echo(row.with(3, 1n << 128n))).toThrow('expected u128')
  expect(() => echo(row.with(5, 1n << bits))).toThrow('expected usize')
  expect(() => echo(row.with(6, 'ab'))).toThrow('expected char')
})
