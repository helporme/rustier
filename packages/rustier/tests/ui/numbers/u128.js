//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u128 = input => rs`let value: u128 = ${input}; value`;

test('preserves the full unsigned 128-bit range', () => {
    const max = (1n << 128n) - 1n;
    expect(u128(max)).toBe(max);
    expect(() => u128(max + 1n)).toThrow(TypeError);
    expect(() => u128(-1n)).toThrow(TypeError);
});
