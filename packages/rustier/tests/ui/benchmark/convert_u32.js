//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const number = 42

bench('u32 FromJs + ToJs', () => rs`
  let value: JsValue = ${number};
  u32::from_js(value)?.to_js(${env})
`)
