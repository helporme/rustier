//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const roundTrip = input => rs`
  let value: JsValue = ${input};
  std::collections::HashSet::<u32>::from_js(value)?.to_js(${env})
`

for (const length of [8, 64, 4096, 16384]) {
  const input = new Set(Array.from({ length }, (_, i) => i))
  bench(`Set ↔ HashSet<u32> (${length} entries)`, () => roundTrip(input))
}
