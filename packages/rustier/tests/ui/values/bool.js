//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const bool = input => rs`let value: bool = ${input}; !value`;
