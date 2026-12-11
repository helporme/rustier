//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const readVec = input => rs`
  let value: JsValue = ${input};
  Ok::<u32, JsCallError>(Vec::<u32>::from_js(value)?.len() as u32)
`

for (const length of [8, 64, 4096, 16384]) {
  const input = Array.from({ length }, (_, i) => i)
  bench(`Vec<u32> FromJs (${length} elements)`, () => readVec(input))
}
