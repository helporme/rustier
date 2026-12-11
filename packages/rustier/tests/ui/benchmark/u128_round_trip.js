//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const wide = 1n << 96n

bench('u128 (BigInt) round trip', () => rs`let value: u128 = ${wide}; value`)
