//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const i128 = input => rs`let value: i128 = ${input}; value`;
