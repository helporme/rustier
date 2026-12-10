//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const string = input => rs`let value: std::string::String = ${input}; value`;
