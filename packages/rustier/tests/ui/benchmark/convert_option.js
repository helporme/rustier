//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const roundTrip = input => rs`
  let value: JsValue = ${input};
  Option::<u32>::from_js(value)?.to_js(${env})
`

bench('Option<u32> Some FromJs + ToJs', () => roundTrip(42))
bench('Option<u32> None FromJs + ToJs', () => roundTrip(undefined))
