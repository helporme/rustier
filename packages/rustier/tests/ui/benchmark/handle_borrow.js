//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'
import { createHandle } from './handle_input.js'

const handle = createHandle()

bench('borrow a handle', () => rs`
  let value: &[u32; 1] = ${handle};
  value[0]
`)
