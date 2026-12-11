//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const input = 42

bench('js! with two numeric arguments, returning an array', () => rs`
  let input: u32 = ${input};
  js!(return [@{input}, @{input}])
`)
