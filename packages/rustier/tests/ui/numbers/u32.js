//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const u32 = input => rs`let value: u32 = ${input}; value`;
