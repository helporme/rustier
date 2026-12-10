//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const takeLength = handle => rs`
    let value: std::vec::Vec<u32> = ${handle};
    value.len() as u32
`;
