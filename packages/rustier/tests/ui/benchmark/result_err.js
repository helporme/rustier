//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('Err → throw and catch RustError', () => {
  try {
    rs`Err::<f64, _>("benchmark error")`
  } catch (error) {
    if (error.name === 'RustError' && error.message === 'benchmark error') return
    throw error
  }
  throw new Error('Expected the Rust snippet to throw')
})
