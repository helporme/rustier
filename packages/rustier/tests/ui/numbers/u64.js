//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const u64 = input => rs`let value: u64 = ${input}; value`;
