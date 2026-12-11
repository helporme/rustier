//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('js! with no arguments, returning a number', () => rs`js!(return 42)`)
