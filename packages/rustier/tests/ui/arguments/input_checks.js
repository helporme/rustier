//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ runtime

import { rs } from 'rustier';

export const inputChecks = (unit, number, value) => rs`let _: () = ${unit}; let _: f64 = ${number}; ${value}`;
