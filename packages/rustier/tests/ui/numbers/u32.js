//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u32 = input => rs`let value: u32 = ${input}; value`;

test('preserves the unsigned 32-bit range', () => {
    expect(u32(4294967295)).toBe(4294967295);
    expect(() => u32(4294967296)).toThrow(TypeError);
    expect(() => u32(-1)).toThrow(TypeError);
});
