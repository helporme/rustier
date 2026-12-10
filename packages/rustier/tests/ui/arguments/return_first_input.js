//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const firstInput = (first, second) => rs`let first = ${first}; let second = ${second}; first`;
