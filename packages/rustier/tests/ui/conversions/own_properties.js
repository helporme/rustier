//@ platform: wasm, wasm64, node
//@ run

import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const convertArray = input => rs`
  let value: JsValue = ${input};
  Vec::<u32>::from_js(value)?.to_js(${env})
`

const convertRecord = input => rs`
  #[derive(rustier::FromJs, rustier::ToJs)]
  struct Record {
    count: u32,
    #[js(rename = "__proto__")]
    label: String,
  }

  let value: JsValue = ${input};
  Record::from_js(value)?.to_js(${env})
`

test('converts an array across chunk boundaries and rejects invalid or inherited elements', () => {
  const input = Array.from({ length: 4097 }, (_, index) => index)
  input[4096] = 0xffffffff
  expect(convertArray(input)).toStrictEqual(input)
  expect(convertArray([])).toStrictEqual([])
  for (const invalid of [-1, 0x100000000, 1.5, '1', null, NaN, Infinity, undefined]) {
    expect(() => convertArray([invalid])).toThrow('expected u32')
  }
  const sparse = Object.setPrototypeOf(Array(1), { 0: 42 })
  expect(() => convertArray(sparse)).toThrow('missing array element 0')
})

test('writes generic array elements as own data properties without invoking inherited setters', () => {
  const write = () => rs`
    (0..129).map(|i| i.to_string()).collect::<Vec<_>>().to_js(${env})
  `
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
  expect(output).toStrictEqual(Array.from({ length: 129 }, (_, index) => String(index)))
  expect(Object.getOwnPropertyDescriptor(output, '128')).toStrictEqual({
    value: '128', enumerable: true, writable: true, configurable: true,
  })
})

test('reads array descriptors in order and stops after the first invalid value', () => {
  const visited = []
  const array = new Proxy([1, 2, 3], {
    get(target, key, receiver) {
      if (key !== 'length') throw new Error('unexpected get')
      return Reflect.get(target, key, receiver)
    },
    getOwnPropertyDescriptor(target, key) {
      visited.push(String(key))
      const descriptor = Reflect.getOwnPropertyDescriptor(target, key)
      if (key === '0') delete target[0]
      if (key === '1') return { configurable: true, get() { return -1 } }
      return descriptor
    },
  })
  expect(() => convertArray(array)).toThrow('expected u32')
  expect(visited).toEqual(['0', '1'])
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

test('public property methods distinguish absent fields and define own data without using setters', () => {
  const prototype = {
    inherited: 2,
    set count(_) { throw new Error('inherited setter should not run') },
  }
  const input = Object.create(prototype)
  input.explicit = undefined
  const correct = rs`
    let value: JsValue = ${input};
    let absent = value.own_field("inherited")?.is_none();
    let present = matches!(value.own_field("explicit")?, Some(v) if v.type_of() == JsValueType::Undefined);
    value.define_field("count", &value.env().new_number(42.0))?;
    Ok::<bool, JsCallError>(absent && present)
  `
  expect(correct).toBe(true)
  expect(Object.getOwnPropertyDescriptor(input, 'count')).toStrictEqual({
    value: 42, enumerable: true, writable: true, configurable: true,
  })
})
