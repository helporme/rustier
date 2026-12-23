//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const makeVec = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    Rs::from(value)
`;

test('exposes an owned vector as an opaque Rust handle', () => {
    const handle = makeVec(42);
    expect(handle.constructor.name).toBe('Rs');
    expect(Array.isArray(handle)).toBe(false);
});
