//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i128 = input => rs`let value: i128 = ${input}; value`;

test('preserves signed 128-bit BigInts', () => {
    const min = -(1n << 127n);
    expect(i128(min)).toBe(min);
    expect(i128(min + 1n)).toBe(min + 1n);
    expect(() => i128(min - 1n)).toThrow(TypeError);
});
