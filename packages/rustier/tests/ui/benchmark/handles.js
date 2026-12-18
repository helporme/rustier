//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
import { rs } from 'rustier'
import { conversion, timing } from '../../bench'

const object = {}
conversion('JsValue', object,
  () => rs`let x: JsValue = ${object}; js!(@{x})`,
  () => rs`js!(JsValue; return globalThis.__rustierBenchInput).map(drop)`)

bench('JsValue.clone()', () => rs`let x: JsValue = ${object}; js!(@{x.clone()})`, timing)
bench('Mixed', () => rs`let x: JsValue = ${object}; js!(@{1u8}; @{()}; @{x})`, timing)
bench('Nested handles', () => rs`
  #[derive(Js)]
  struct Pair { a: JsValue, b: JsValue }
  let value: JsValue = ${object};
  js!(@{Pair { a: value.clone(), b: value }})
`, timing)

// Allow finalizers to run between short samples.
bench('Rs<String>', () => rs`js!(@{Rs::new("hello".to_owned())})`, { time: 60, warmupTime: 15 })
const handle = rs`js!(return @{Rs::new(1u8)})`
bench('Read Rs<u8>', () => rs`let x: JsValue = ${handle}; x.to::<Rs<u8>>().map(drop)`, timing)
