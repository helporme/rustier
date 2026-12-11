//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const writeVec = count => rs`
  let count: u32 = ${count};
  (0..count).collect::<Vec<_>>().to_js(${env})
`

for (const count of [8, 64, 4096, 16384]) {
  bench(`build Vec<u32> + ToJs (${count} elements)`, () => writeVec(count))
}
