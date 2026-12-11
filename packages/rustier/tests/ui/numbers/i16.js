//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i16 = input => rs`let value: i16 = ${input}; value`;

test('preserves the i16 bounds', () => {
    expect(i16(-32768)).toBe(-32768);
    expect(i16(32767)).toBe(32767);
    expect(() => i16(32768)).toThrow(TypeError);
});
