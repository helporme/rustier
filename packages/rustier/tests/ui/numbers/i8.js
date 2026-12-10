//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const i8 = input => rs`let value: i8 = ${input}; value`;
