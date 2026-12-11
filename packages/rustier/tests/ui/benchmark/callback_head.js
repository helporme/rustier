//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const input = 42
const increment = value => value + 1

bench('invoke a JS callback and use its result in Rust', () => rs`
  let callback: JsValue = ${increment};
  let input: u32 = ${input};
  let value = js!(return @{callback}(@{input}))?;
  Ok::<u32, JsCallError>(value.as_u32().unwrap() + 1)
`)
