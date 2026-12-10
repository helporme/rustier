//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const i64 = input => rs`let value: i64 = ${input}; value`;
