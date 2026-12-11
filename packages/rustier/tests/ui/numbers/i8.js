//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i8 = input => rs`let value: i8 = ${input}; value`;

test('preserves the i8 bounds', () => {
    expect(i8(-128)).toBe(-128);
    expect(i8(127)).toBe(127);
    expect(() => i8(128)).toThrow(TypeError);
});
