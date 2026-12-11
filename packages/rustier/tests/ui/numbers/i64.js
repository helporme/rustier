//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i64 = input => rs`let value: i64 = ${input}; value`;

test('preserves signed 64-bit BigInts', () => {
    const min = -(1n << 63n);
    expect(i64(min)).toBe(min);
    expect(i64(-1n)).toBe(-1n);
    expect(() => i64(min - 1n)).toThrow(TypeError);
});
