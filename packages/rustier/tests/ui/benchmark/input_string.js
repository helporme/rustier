//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const text = 'Rustier: café 🌿'

bench('UTF-8 string argument → unit', () => rs`let _: String = ${text};`)
