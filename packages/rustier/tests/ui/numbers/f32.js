//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const f32 = input => rs`let value: f32 = ${input}; value`;
