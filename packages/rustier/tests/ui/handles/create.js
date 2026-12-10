//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const makeVec = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    value
`;
