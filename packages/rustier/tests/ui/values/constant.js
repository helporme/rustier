//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const constant = () => rs`10.0f64`;
