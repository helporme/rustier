//@ platform: wasm, node
//@ transformed
//@ abi_target

import { env, rs } from 'rustier';

export const array = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    value.to_js(${env}).unwrap()
`;
