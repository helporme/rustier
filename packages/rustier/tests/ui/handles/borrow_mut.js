//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const push = (handle, input) => rs`
    let value: &mut std::vec::Vec<u32> = ${handle};
    value.push(${input});
`;
