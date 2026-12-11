//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const input = [42, true, 'rustier']

bench('(u32, bool, String) FromJs + ToJs', () => rs`
  let value: JsValue = ${input};
  <(u32, bool, String)>::from_js(value)?.to_js(${env})
`)
