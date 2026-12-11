//@ run
//@ abi

import { bench } from 'vitest'
import { rs } from 'rustier'

const object = { value: 42 }

bench('opaque JS object round trip', () => rs`let value: JsValue = ${object}; value`)
