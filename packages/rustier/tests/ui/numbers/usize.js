//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const usize = input => rs`let value: usize = ${input}; value`;
