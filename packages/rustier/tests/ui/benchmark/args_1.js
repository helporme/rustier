//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const a = 1.5

bench('1 f64 argument → unit', () => rs`let _: f64 = ${a};`)
