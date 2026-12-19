//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

for (const [label, value] of [['None', undefined], ['Some', 42]]) {
  bench(`Option<u32> / ${label}`, () => rs`
    let x: JsValue = ${value};
    js!(return @{x.to::<Option<u32>>()?})
  `, timing)
}
for (const value of [undefined, '', 'hello']) {
  bench(`Option<String> / ${JSON.stringify(value)}`, () => rs`
    let x: JsValue = ${value};
    js!(return @{x.to::<Option<String>>()?})
  `, timing)
}
for (const [label, value] of [['None', undefined], ['Some', {}]]) {
  bench(`Option<JsValue> / ${label}`, () => rs`
    let x: JsValue = ${value};
    js!(return @{x.to::<Option<JsValue>>()?})
  `, timing)
}
for (const [label, value] of [
  ['absent', Array(1024).fill(undefined)],
  ['present', Array(1024).fill(42)],
  ['alternating', Array.from({ length: 1024 }, (_, i) => i % 2 ? i : undefined)],
]) {
  bench(`Vec<Option<u32>> / ${label}`, () => rs`
    let x: JsValue = ${value};
    js!(return @{x.to::<Vec<Option<u32>>>()?})
  `, timing)
}
for (const value of [{}, { id: 1 }, { id: 1, name: 'hello' }]) {
  bench(`Optional fields / ${Object.keys(value).length}`, () => rs`
    #[derive(Js)]
    struct Row { id: Option<u32>, name: Option<String> }
    let x: JsValue = ${value};
    js!(return @{x.to::<Row>()?})
  `, timing)
}
for (const value of [{ type: 'Idle' }, { type: 'Ready', id: 1 }, { type: 'Error', message: 'oops' }]) {
  bench(`Tagged / ${value.type}`, () => rs`
    #[derive(Js)]
    enum State { Idle, Ready { id: u32 }, Error { message: String } }
    let x: JsValue = ${value};
    js!(return @{x.to::<State>()?})
  `, timing)
}
for (const size of [2, 8, 32]) {
  for (const i of new Set([0, size / 2, size - 1])) {
    const value = `V${i}`
    bench(`Decode unit enum / ${size} variants / ${value}`, () => rs`
      #[derive(Js)]
      enum Small { V0, V1 }
      #[derive(Js)]
      enum Medium { V0, V1, V2, V3, V4, V5, V6, V7 }
      #[derive(Js)]
      enum Large {
        V0, V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15,
        V16, V17, V18, V19, V20, V21, V22, V23, V24, V25, V26, V27, V28, V29, V30, V31,
      }
      let x: JsValue = ${value};
      let size: u32 = ${size};
      match size {
        2 => x.to::<Small>().map(drop),
        8 => x.to::<Medium>().map(drop),
        _ => x.to::<Large>().map(drop),
      }
    `, timing)
  }
}
