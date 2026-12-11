//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u64 = input => rs`let value: u64 = ${input}; value`;

test('preserves the full unsigned 64-bit range', () => {
    const max = (1n << 64n) - 1n;
    expect(u64(max)).toBe(max);
    expect(() => u64(max + 1n)).toThrow(TypeError);
    expect(() => u64(-1n)).toThrow(TypeError);
});
