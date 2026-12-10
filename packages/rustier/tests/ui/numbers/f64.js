//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const f64 = input => rs`let value: f64 = ${input}; value`;
