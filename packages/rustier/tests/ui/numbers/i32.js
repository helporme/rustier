//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i32 = input => rs`let value: i32 = ${input}; value`;

test('preserves the i32 bounds', () => {
    expect(i32(-2147483648)).toBe(-2147483648);
    expect(i32(2147483647)).toBe(2147483647);
    expect(() => i32(2147483648)).toThrow(TypeError);
});
