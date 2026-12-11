//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

bench('Ok(f64)', () => rs`Ok::<f64, JsCallError>(42.5)`)
