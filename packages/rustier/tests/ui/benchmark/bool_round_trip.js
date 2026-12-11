//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const flag = true

bench('bool round trip', () => rs`let value: bool = ${flag}; value`)
