//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const input = Array.from({ length: 8 }, (_, i) => i)

bench('[u32; 8] FromJs + ToJs', () => rs`
  let value: JsValue = ${input};
  <[u32; 8]>::from_js(value)?.to_js(${env})
`)
