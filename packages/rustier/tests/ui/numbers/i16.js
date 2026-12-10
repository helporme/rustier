//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const i16 = input => rs`let value: i16 = ${input}; value`;
