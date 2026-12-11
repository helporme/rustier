//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const input = 42

bench('return a Rust number and build the array in JS', () => {
  const value = rs`let input: u32 = ${input}; input`
  return [value, value]
})
