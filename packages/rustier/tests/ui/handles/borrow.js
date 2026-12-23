//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const length = handle => rs`
    let value: &std::vec::Vec<u32> = ${handle};
    value.len() as u32
`;

test('borrows a vector without consuming its handle', () => {
    const handle = rs`vec![1u32, 2, 3].into_handle()`;
    expect(length(handle)).toBe(3);
    expect(length(handle)).toBe(3);
});
