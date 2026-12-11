//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const a = 1.5, b = 2.5, c = 3.5, d = 4.5, e = 5.5, f = 6.5, g = 7.5, h = 8.5

bench('8 f64 arguments → unit', () => rs`
  let _: f64 = ${a};
  let _: f64 = ${b};
  let _: f64 = ${c};
  let _: f64 = ${d};
  let _: f64 = ${e};
  let _: f64 = ${f};
  let _: f64 = ${g};
  let _: f64 = ${h};
`)
