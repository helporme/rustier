//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const usize = input => rs`let value: usize = ${input}; value`;

test('round-trips an unsigned pointer-sized BigInt', () => {
    const value = (1n << 32n) - 1n;
    expect(usize(value)).toBe(value);
    expect(() => usize(-1n)).toThrow(TypeError);
    expect(() => usize(1n << 64n)).toThrow(TypeError);
});
