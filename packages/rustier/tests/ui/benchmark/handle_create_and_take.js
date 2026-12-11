//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'
import { createHandle } from './handle_input.js'

bench('create a handle and move its value back into Rust', () => {
  const handle = createHandle()
  return rs`
    let value: [u32; 1] = ${handle};
    value[0]
  `
}, {
  // Taking the Rust value does not release its JS wrapper.
  time: 0, iterations: 100_000,
  warmupTime: 0, warmupIterations: 20_000,
})
