//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const signed = -0x1_0000_0000n

bench('i64 (BigInt) round trip', () => rs`let value: i64 = ${signed}; value`)
