//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const interpolation = input => rs`${input}`;
