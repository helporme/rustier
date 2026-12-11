//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('no arguments → f64', () => rs`42.5f64`)
