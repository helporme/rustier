//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const multipleInputs = (first, second) => rs`let left = ${first}; let right = ${second}; let _ = left; right`;
