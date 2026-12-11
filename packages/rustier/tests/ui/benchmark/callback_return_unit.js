//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('js! with no arguments, returning unit', () => rs`js!(void 0)`)
