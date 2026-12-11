//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const takeLength = handle => rs`
    let value: std::vec::Vec<u32> = ${handle};
    value.len() as u32
`;

test('moves the vector out of its handle exactly once', () => {
    const handle = rs`vec![1u32, 2, 3]`;
    expect(takeLength(handle)).toBe(3);
    expect(() => takeLength(handle)).toThrow(/moved/i);
});
