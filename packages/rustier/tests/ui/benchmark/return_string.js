//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('no arguments → UTF-8 string', () => rs`"Rustier: café 🌿".to_owned()`)
