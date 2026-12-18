//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const array = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    JsValue::from(${env}, value).unwrap()
`;

test('converts a Vec to a JavaScript array', () => {
    expect(array(42)).toEqual([42]);
});
