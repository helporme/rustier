//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('no arguments → unit', () => rs`()`)
