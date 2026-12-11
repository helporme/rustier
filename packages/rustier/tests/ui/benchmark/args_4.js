//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const a = 1.5, b = 2.5, c = 3.5, d = 4.5

bench('4 f64 arguments → unit', () => rs`
  let _: f64 = ${a};
  let _: f64 = ${b};
  let _: f64 = ${c};
  let _: f64 = ${d};
`)
