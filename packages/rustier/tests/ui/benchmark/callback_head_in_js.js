//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const input = 42
const increment = value => value + 1

bench('invoke the callback in JS and pass its result into Rust', () => {
  const result = increment(input)
  return rs`let value: u32 = ${result}; value + 1`
})
