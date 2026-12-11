//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const roundTrip = input => rs`
  let value: JsValue = ${input};
  std::collections::HashMap::<u32, u32>::from_js(value)?.to_js(${env})
`

for (const length of [8, 64, 4096, 16384]) {
  const input = new Map(Array.from({ length }, (_, i) => [i, i + 1]))
  bench(`Map ↔ HashMap<u32, u32> (${length} entries)`, () => roundTrip(input))
}
