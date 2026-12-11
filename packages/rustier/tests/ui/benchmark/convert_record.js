//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const roundTrip = input => rs`
  let value: JsValue = ${input};
  std::collections::HashMap::<String, u32>::from_js(value)?.to_js(${env})
`

for (const length of [8, 64, 4096, 16384]) {
  const input = Object.fromEntries(Array.from({ length }, (_, i) => [`key${i}`, i]))
  bench(`plain object ↔ HashMap<String, u32> (${length} entries)`, () => roundTrip(input))
}
