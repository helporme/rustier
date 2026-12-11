//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u16 = input => rs`let value: u16 = ${input}; value`;

test('preserves the unsigned 16-bit range', () => {
    expect(u16(65535)).toBe(65535);
    expect(() => u16(65536)).toThrow(TypeError);
    expect(() => u16(-1)).toThrow(TypeError);
});
