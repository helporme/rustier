//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'
import { createHandle } from './handle_input.js'

const handle = createHandle()

bench('mutably borrow a handle', () => rs`
  let value: &mut [u32; 1] = ${handle};
  value[0] = value[0].wrapping_add(1);
`)
