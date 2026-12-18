//@ platform: wasm, wasm64, node
//@ run

import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const convertArray = input => rs`
  let value: JsValue = ${input};
  JsValue::from(${env}, value.to::<Vec<u32>>()?)
`

const convertRecord = input => rs`
  #[derive(rustier::Js)]
  struct Record {
    count: u32,
    #[js(rename = "__proto__")]
    label: String,
  }

  let value: JsValue = ${input};
  JsValue::from(${env}, value.to::<Record>()?)
`

test('reads inherited elements and validates holes as undefined', () => {
  const input = Array.from({ length: 4097 }, (_, index) => index)
  input[4096] = 0xffffffff
  expect(convertArray(input)).toStrictEqual(input)
  expect(convertArray([])).toStrictEqual([])
  for (const invalid of [-1, 0x100000000, 1.5, '1', null, NaN, Infinity, undefined]) {
    expect(() => convertArray([invalid])).toThrow('expected u32')
  }
  expect(convertArray(Object.setPrototypeOf(Array(1), { 0: 42 }))).toStrictEqual([42])
  expect(() => convertArray(Array(1))).toThrow('expected u32')
})

test('generic vectors, fixed arrays and tuples also use ordinary indexing', () => {
  const input = Object.setPrototypeOf(Array(2), { 0: 'hello' })
  expect(rs`
    let value: JsValue = ${input};
    type Pair = (String, Option<String>);
    let vector = value.clone().to::<Vec<Option<String>>>()?;
    let array = value.clone().to::<[Option<String>; 2]>()?;
    let tuple = value.to::<Pair>()?;
    JsValue::from(${env}, (vector, array, tuple))
  `).toStrictEqual([['hello', undefined], ['hello', undefined], ['hello', undefined]])
})

test.each([
  ['generic', () => rs`
    JsValue::from(${env}, (0..129).map(|i| i.to_string()).collect::<Vec<_>>())
  `, String],
  ['numeric', () => rs`
    JsValue::from(${env}, (0u32..129).collect::<Vec<_>>())
  `, Number],
])('writes %s array elements without invoking inherited setters', (_, write, item) => {
  const original = Object.getOwnPropertyDescriptor(Array.prototype, '128')
  let output
  Object.defineProperty(Array.prototype, '128', {
    configurable: true,
    set() { throw new Error('inherited setter should not run') },
  })
  try {
    output = write()
  } finally {
    if (original) Object.defineProperty(Array.prototype, '128', original)
    else delete Array.prototype[128]
  }
  expect(Array.isArray(output)).toBe(true)
  expect(Object.getPrototypeOf(output)).toBe(Array.prototype)
  expect(output).toStrictEqual(Array.from({ length: 129 }, (_, index) => item(index)))
  expect(Object.getOwnPropertyDescriptor(output, '128')).toStrictEqual({
    value: item(128), enumerable: true, writable: true, configurable: true,
  })
})

test('reads length once and stops indexing after the first invalid value', () => {
  const visited = []
  const array = new Proxy([1, 2, 3], {
    get(target, key, receiver) {
      visited.push(key)
      if (key === '1') return -1
      return Reflect.get(target, key, receiver)
    },
    getOwnPropertyDescriptor() { throw new Error('unexpected descriptor lookup') },
  })
  expect(() => convertArray(array)).toThrow('expected u32')
  expect(visited).toEqual(['length', '0', '1'])
})

test('uses the captured descriptor and writes __proto__ as an own data field', () => {
  const fields = { count: 3, ['__proto__']: 'plain' }
  const record = new Proxy(fields, {
    get() { throw new Error('unexpected get') },
    getOwnPropertyDescriptor(target, key) {
      const descriptor = Reflect.getOwnPropertyDescriptor(target, key)
      if (key === 'count') Reflect.deleteProperty(target, key)
      return descriptor
    },
  })
  expect(convertRecord(record)).toStrictEqual({ count: 3, ['__proto__']: 'plain' })
})

test('record conversion distinguishes missing fields from own undefined fields', () => {
  const input = Object.setPrototypeOf({ ['__proto__']: 'plain' }, { count: 2 })
  expect(() => convertRecord(input)).toThrow('missing required field `count`')
  input.count = undefined
  expect(() => convertRecord(input)).toThrow('expected u32')
})
