//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const input = { x: 7, y: 9, label: 'origin' }

bench('struct FromJs + ToJs (3 fields)', () => rs`
  #[derive(rustier::FromJs, rustier::ToJs)]
  struct Point {
    x: u32,
    y: u32,
    label: String,
  }

  let value: JsValue = ${input};
  Point::from_js(value)?.to_js(${env})
`)
