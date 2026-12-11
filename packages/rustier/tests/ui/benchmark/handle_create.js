//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('create and return a handle', () => rs`[42u32; 1]`, {
  // The JS wrappers are released by finalizers, which need a turn of the event loop.
  time: 0, iterations: 100_000,
  warmupTime: 0, warmupIterations: 20_000,
})
