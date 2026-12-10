//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const i32 = input => rs`let value: i32 = ${input}; value`;
