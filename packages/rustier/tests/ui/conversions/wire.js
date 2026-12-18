//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { expect, test } from 'vitest'
import { rs } from 'rustier'

test('distinguishes a discarded result from an explicit result for the same body', () => {
  const calls = []
  const push = value => calls.push(value)
  expect(rs`
    let cb: JsValue = ${push};
    let _: () = js!(@{cb.clone()}(@{1u32}))?;
    let result = js!(JsValue; @{cb.clone()}(@{2u32}))?;
    js!((); @{cb}(@{3u32}))?;
    Ok(result)
  `).toBeUndefined()
  expect(calls).toEqual([1, 2, 3])
  expect(() => rs`js!((); return 1)`).toThrow('expected null or undefined')
  expect(() => rs`js!(const id = @{vec![1u32]}; throw new Error("discard failed"))`).toThrow('discard failed')
})

test('fixed results survive memory growth and a nested typed call during a getter', () => {
  const input = {
    a: 10,
    get b() {
      return rs`
        let bytes = vec![1u8; 8 * 1024 * 1024];
        std::hint::black_box(&bytes);
        js!(u32; return 42)
      `
    },
  }
  const read = value => rs`
    #[derive(Js)]
    struct Pair { a: u32, b: u32 }
    let value: JsValue = ${value};
    let pair = js!(Pair; return @{value})?;
    Ok(pair.a + pair.b)
  `
  expect(read({ a: 1, b: 2 })).toBe(3)
  expect(read(input)).toBe(52)
  expect(read({ a: 3, b: 4 })).toBe(7)
})

test('writes string lengths in UTF-8 bytes across repeated buffer growth', () => {
  const input = ['', 'a'.repeat(242), '🌱', '東'.repeat(3500), '\uFEFF', '\uD800', 'last']
  const result = rs`
    let value: JsValue = ${input};
    let strings = js!(Vec<String>; return @{value})?;
    js!(return @{strings})
  `
  expect(result).toStrictEqual(input.map(s => s.toWellFormed()))
})

test('a nested variable-length result cannot overwrite the outer prefix', () => {
  const echo = input => rs`
    let value: JsValue = ${input};
    let values = js!(Vec<String>; return @{value})?;
    js!(return @{values})
  `
  const nested = ['outer', '']
  Object.defineProperty(nested, '1', {
    get() {
      expect(echo(['inner'])).toEqual(['inner'])
      expect(() => echo(['bad', 1])).toThrow('expected String')
      return 'tail'
    },
  })
  expect(echo(nested)).toEqual(['outer', 'tail'])
  expect(echo(['next'])).toEqual(['next'])
})

test('round-trips maps, sets and tagged variants with named and positional fields', () => {
  const echo = value => rs`
    use std::collections::{BTreeMap, BTreeSet};
    #[derive(Js)]
    struct Key(u32, String);
    #[derive(Js)]
    #[js(tag = "kind")]
    enum Event {
      Idle,
      #[js(rename = "add!")]
      Add(Key, BTreeSet<u32>),
      Batch { items: BTreeMap<u32, Vec<String>> },
    }
    let value: JsValue = ${value};
    let events = js!(BTreeMap<String, Event>; return @{value})?;
    js!(return @{events})
  `
  const input = {
    ['__proto__']: { kind: 'Idle' },
    add: { kind: 'add!', values: [[1, 'a'], new Set([2, 3])] },
    batch: { kind: 'Batch', items: new Map([[7, ['🌱'.repeat(512), 'z']]]) },
  }
  const output = echo(input)
  expect(output).toStrictEqual(input)
  expect(Object.getPrototypeOf(output)).toBe(Object.prototype)
  expect(() => echo({ x: { kind: 'Unknown' } })).toThrow('unknown Event variant')
  expect(() => echo({ x: { kind: 'add!', values: [[1, 'a']] } })).toThrow('length')
  expect(() => echo({ x: { kind: 'add!', values: [[1, 'a'], []] } })).toThrow()
  expect(() => echo({ x: { kind: 'Batch', items: {} } })).toThrow()
  expect(() => echo(new Map())).toThrow('expected a record')
})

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
