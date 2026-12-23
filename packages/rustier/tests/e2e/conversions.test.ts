import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const record = (x: unknown) => rs`let record: handy_crate::conversions::Record<u8> = ${x}; record`
const item = (x: unknown) => rs`let item: handy_crate::conversions::Item = ${x}; item`
const collections = (x: unknown) => rs`let data: handy_crate::conversions::Collections = ${x}; data`

test('rs converts owned inputs and results without explicit JsValue calls', () => {
  const values = rs`vec![3u32, 1, 2]`
  expect(values).toStrictEqual([3, 1, 2])
  const sort = (input: unknown) => rs`
    let mut values: Vec<u32> = ${input};
    values.sort();
    Ok(values)
  `
  expect(sort(values)).toStrictEqual([1, 2, 3])
  expect(values).toStrictEqual([3, 1, 2])
  expect(() => sort([1, -2])).toThrow('expected u32')
  expect(rs`#[derive(Js)] struct Point { x: i32 } Point { x: 42 }`).toStrictEqual({ x: 42 })
  expect(rs`let n: Option<i32> = ${null}; n`).toBeUndefined()
  expect(rs`let c: char = ${'🌱'}; c`).toBe('🌱')
})

test('rs converts records in batches without skipping the Rust body or repeating getters', () => {
  const shift = (points: unknown, dx: number) => rs`
    #[derive(Js)]
    struct Point { x: u32, y: f64 }
    let mut points: Vec<Point> = ${points};
    let dx: u32 = ${dx};
    for point in &mut points { point.x += dx; }
    Ok(points)
  `
  const points = Array.from({ length: 1024 }, (_, x) => ({ x, y: x + 0.5 }))
  expect(shift(points, 3)).toStrictEqual(points.map(({ x, y }) => ({ x: x + 3, y })))
  const visited: string[] = []
  const first = {
    get x() {
      visited.push('x')
      expect(shift([{ x: 5, y: 1 }], 1)).toStrictEqual([{ x: 6, y: 1 }])
      return 2
    },
    get y() { visited.push('y'); return 3 },
  }
  const invalid = {
    get x() { visited.push('invalid'); return -1 },
    get y() { throw new Error('unexpected getter') },
  }
  expect(() => shift([first, invalid], 1)).toThrow('expected u32')
  expect(visited).toEqual(['x', 'y', 'invalid'])
  expect(shift([], 1)).toStrictEqual([])
})

test('rs preserves JavaScript identity in records that cannot use a binary representation', () => {
  const token = {}
  const rows = [{ token, id: 1 }, { token, id: 2 }]
  const output = rs`
    #[derive(Js)]
    struct Entry { token: JsValue, id: u32 }
    let entries: Vec<Entry> = ${rows};
    entries
  `
  expect(output).toStrictEqual(rows)
  expect(output[0].token).toBe(token)
  expect(output[1].token).toBe(token)
})

test('the rs boundary propagates errors from custom encoders', () => {
  const fail = () => rs`
    struct Invalid;
    unsafe impl Js for Invalid {
      type Repr = i32;
      fn encode(self, _: &mut rustier::Encoder) -> Result<(), JsError> {
        Err(JsError::new("cannot encode"))
      }
      fn decode(_: &mut rustier::Decoder) -> Result<Self, JsError> {
        Err(JsError::new("cannot decode"))
      }
    }
    Ok(Invalid)
  `
  expect(fail).toThrow('cannot encode')
})

test('composes manual and derived representations in both directions', () => {
  const convert = (input: unknown) => rs`
    use rustier::repr::{Field, Object};
    struct Age(u8);
    unsafe impl Js for Age {
      type Repr = Object<(Field<"years", u8>,)>;
      fn encode(self, out: &mut rustier::Encoder) -> Result<(), JsError> {
        if self.0 == 0 { return Err(JsError::new("zero age")); }
        out.object()?;
        out.field("years", self.0)
      }
      fn decode(input: &mut rustier::Decoder) -> Result<Self, JsError> {
        let age = input.field("years")?;
        if age > 120 { return Err(JsError::new("invalid age")); }
        Ok(Self(age))
      }
    }
    #[derive(Js)]
    struct User { name: String, age: Age }

    let input: JsValue = ${input};
    let users = js!(Vec<User>; return @{input})?;
    js!(return @{users})
  `
  const users = [{ name: 'Alice', age: { years: 31 } }, { name: 'Bob', age: { years: 24 } }]
  expect(convert(users)).toStrictEqual(users)
  expect(convert([])).toStrictEqual([])
  const many = Array.from({ length: 4096 }, (_, i) => ({ name: `🌱${i}`, age: { years: 42 } }))
  expect(convert(many)).toStrictEqual(many)
  expect(() => convert([{ name: 'A', age: { years: 121 } }])).toThrow('invalid age')
  expect(() => convert([{ name: 'B', age: { years: 0 } }])).toThrow('zero age')
})

test('mixes records with ordinary arguments and preserves own-property semantics', () => {
  const convert = (input: unknown) => rs`
    #[derive(Js)]
    struct Data {
      #[js(rename = "__proto__")]
      name: String,
      count: u32,
      optional: Option<bool>,
      values: Vec<i16>,
    }

    let input: JsValue = ${input};
    let data = js!(Data; return @{input.clone()})?;
    js!(return [@{input}, @{1u32}, @{data}, arguments.length])
  `
  const input = {
    ['__proto__']: '🌱',
    get count() { return this['__proto__'].length },
    values: [-32768, 0, 32767],
  }
  const result = convert(input)
  expect(result[0]).toBe(input)
  expect(result[1]).toBe(1)
  expect(result[2]).toStrictEqual({ ...input, optional: undefined })
  expect(Object.getPrototypeOf(result[2])).toBe(Object.prototype)
  expect(result[3]).toBe(3)
  expect(() => convert(Object.create(input))).toThrow('missing required field')
  expect(() => convert({ ...input, count: 1.5 })).toThrow('expected u32')
  expect(() => convert({ ...input, values: [32768] })).toThrow('expected i16')
})

test('shares the call buffer across fixed and dynamic records without exposing metadata', () => {
  expect(rs`
    #[derive(Js)]
    struct Point { x: u32, y: i8 }
    #[derive(Js)]
    struct Label { text: String }
    js!(return [@{Point { x: 5, y: -3 }}, @{()}, @{Label { text: "🌱".into() }},
      @{7u16}, @{Point { x: 42, y: 1 }}, arguments.length])
  `).toStrictEqual([{ x: 5, y: -3 }, undefined, { text: '🌱' }, 7, { x: 42, y: 1 }, 5])
})

test('converts private and generic fields, including magic own keys', () => {
  const input = { someValue: 3, ['__proto__']: 'plain', ignored: 42 }
  for (const opt of [{}, { optional: undefined }, { optional: null }]) {
    const out = record({ ...input, ...opt })
    expect(Object.getPrototypeOf(out)).toBe(Object.prototype)
    expect(Object.hasOwn(out, '__proto__')).toBe(true)
    expect(out).toStrictEqual({ someValue: 3, ['__proto__']: 'plain', optional: undefined })
  }
  expect(() => record(Object.create(input))).toThrow('missing required field')
  const accessor = { ...input, get someValue(): number { return this['__proto__'].length } }
  expect(record(accessor).someValue).toBe(5)
  for (const someValue of [-1, 256, 0.5, Infinity, NaN, '3']) {
    expect(() => record({ ...input, someValue })).toThrow('expected u8')
  }
})

test('converts tagged and unit enums, preserving tuple variant arity', () => {
  for (const x of [{ kind: 'Empty' }, { kind: 'Named', count: 4 }, { kind: 'Pair', values: ['pear!', -4] }]) {
    expect(item(x)).toStrictEqual(x)
  }
  expect(() => item({ kind: 'Pair', values: ['green_apple'] })).toThrow('length')
  expect(() => item({ kind: 'Pair', values: ['Cherry', 3] })).toThrow('unknown Fruit variant')
})

test('converts generic enum payloads using the concrete type argument', () => {
  const bytes = (x: unknown) => rs`handy_crate::conversions::round_trip::<handy_crate::conversions::Batch<u8>>(${x})`
  const fruits = (x: unknown) => rs`use handy_crate::conversions::{round_trip, Batch, Fruit}; round_trip::<Batch<Fruit>>(${x})`
  const one = { type: 'One', values: [255] }
  const many = { type: 'Many', items: ['green_apple', 'pear!'] }

  expect(bytes({ type: 'Empty' })).toStrictEqual({ type: 'Empty' })
  expect(bytes(one)).toStrictEqual(one)
  expect(fruits(many)).toStrictEqual(many)
  expect(() => bytes(many)).toThrow('expected u8')
})

test('recursively converts generic structs', () => {
  const tree = { value: 1, children: [{ value: 2, children: [] }] }
  expect(rs`handy_crate::conversions::round_trip::<handy_crate::conversions::Tree<u32>>(${tree})`).toStrictEqual(tree)
})

test('explicit Rs fields only move the payload when taken after successful decoding', () => {
  const ticket = () => rs`JsValue::from(${env}, handy_crate::conversions::Ticket { payload: Rs::new(String::from("Fluffy")), count: 1 })`
  const read = (value: unknown) => rs`
    let t = JsValue::to::<handy_crate::conversions::Ticket<String>>(${value})?;
    t.payload.take().ok_or_else(|| JsError::new("payload moved"))
  `
  const value = ticket()
  expect(rs`let value: JsValue = ${value.token}; value.as_rust_handle::<String>().is_some()`).toBe(true)
  expect(read(value)).toBe('Fluffy')
  expect(() => read(value)).toThrow('moved')
  expect(() => read({ token: 'Fluffy', count: 1 })).toThrow('expected a registered Rust handle')
  expect(() => read({ count: 1 })).toThrow('missing required field')
  const invalid = { ...ticket(), count: -1 }
  expect(() => read(invalid)).toThrow('expected u8')
  expect(read({ ...invalid, count: 1 })).toBe('Fluffy')
})

test('tuple variants accept ordinary Rust handles without conversion traits', () => {
  const handle = rs`handy_crate::CopyValue(42).into_handle()`
  const value = { type: 'Store', values: [handle] }
  const convert = (input: unknown) => rs`handy_crate::conversions::round_trip::<handy_crate::conversions::Action<handy_crate::CopyValue>>(${input})`
  expect(() => convert({ ...value, values: [rs`vec![42u32].into_handle()`] })).toThrow('expected Rust handle')
  const out = convert(value)
  expect(out.type).toBe('Store')
  expect(rs`let value: handy_crate::CopyValue = take(${out.values[0]})?; value.0`).toBe(42)
  expect(rs`let value: JsValue = ${handle}; value.as_rust_handle::<handy_crate::CopyValue>().unwrap().take().is_none()`).toBe(true)
})

test('round-trips wide integers without passing through JS number', () => {
  const convert = (x: unknown) => rs`handy_crate::conversions::round_trip::<(i64, u64, i128, u128, isize, usize)>(${x})`
  const bits = BigInt(rs`usize::BITS`)
  const min = [-(1n << 63n), 0n, -(1n << 127n), 0n, -(1n << (bits - 1n)), 0n]
  const max = [(1n << 63n) - 1n, (1n << 64n) - 1n, (1n << 127n) - 1n, (1n << 128n) - 1n, (1n << (bits - 1n)) - 1n, (1n << bits) - 1n]
  expect(convert(min)).toStrictEqual(min)
  expect(convert(max)).toStrictEqual(max)
  for (const [i, value] of max.entries()) {
    for (const invalid of [min[i] - 1n, value + 1n, 0]) {
      const input: unknown[] = [...max]
      input[i] = invalid
      expect(() => convert(input)).toThrow('expected')
    }
  }
})

test('unit reads null and undefined, and writes undefined', () => {
  const unit = (x: unknown) => rs`handy_crate::conversions::round_trip::<()>(${x})`
  expect(unit(null)).toBeUndefined()
  expect(unit(undefined)).toBeUndefined()
  expect(() => unit(false)).toThrow('expected null or undefined')
})

test('uses native JS collections and selects map shape even for empty maps', () => {
  const input = {
    array: [1, -2], tuple: [1.5, true], vec: ['a', '🌱'], set: new Set([1, 2]),
    ordered_set: new Set(['a']), record: { ['__proto__']: { kind: 'Empty' } }, map: new Map([[5, 7]]),
  }
  expect(collections(input)).toStrictEqual(input)
  expect(collections({ ...input, record: {}, map: new Map() }).map).toBeInstanceOf(Map)
  expect(() => collections({ ...input, array: [1] })).toThrow('length')
  expect(() => collections({ ...input, tuple: [1, true, 3] })).toThrow('length')
  expect(() => collections({ ...input, set: [] })).toThrow()
  expect(() => collections({ ...input, map: {} })).toThrow()
})

test('selects map representation by Rust key type, not by entries', () => {
  const strings = (x: unknown) => rs`handy_crate::conversions::round_trip::<std::collections::BTreeMap<String, u8>>(${x})`
  const numbers = (x: unknown) => rs`handy_crate::conversions::round_trip::<std::collections::HashMap<u8, String>>(${x})`
  expect(strings({})).toStrictEqual({})
  expect(strings({ ['__proto__']: 42 })).toStrictEqual({ ['__proto__']: 42 })
  expect(numbers(new Map())).toStrictEqual(new Map())
  expect(numbers(new Map([[1, 'one']]))).toStrictEqual(new Map([[1, 'one']]))
})

test('a generic field is optional only when instantiated with Option', () => {
  const input = { ['__proto__']: 'own' }
  expect(rs`handy_crate::conversions::round_trip::<handy_crate::conversions::Record<Option<u8>>>(${input})`).toStrictEqual({
    someValue: undefined, ['__proto__']: 'own', optional: undefined,
  })
  expect(() => rs`handy_crate::conversions::round_trip::<handy_crate::conversions::Record<JsValue>>(${input})`).toThrow('missing required field')
})
