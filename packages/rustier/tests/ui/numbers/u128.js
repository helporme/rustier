//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const u128 = input => rs`let value: u128 = ${input}; value`;
