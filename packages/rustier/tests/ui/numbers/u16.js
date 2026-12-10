//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const u16 = input => rs`let value: u16 = ${input}; value`;
