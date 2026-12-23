//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const push = (handle, input) => rs`
    let value: &mut std::vec::Vec<u32> = ${handle};
    value.push(${input});
`;

test('mutates the vector stored in the handle', () => {
    const handle = rs`vec![1u32].into_handle()`;
    expect(push(handle, 42)).toBeUndefined();
    expect(rs`let value: &Vec<u32> = ${handle}; value[1]`).toBe(42);
});
