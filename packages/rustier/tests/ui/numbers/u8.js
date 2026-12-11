//@ platform: wasm, node
//@ transformed
//@ abi
//@ runtime
//@ mir
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const u8 = input => rs`let x: u8 = ${input}; x`;

test('preserves the unsigned 8-bit range', () => {
    expect(u8(0)).toBe(0);
    expect(u8(255)).toBe(255);
    expect(() => u8(256)).toThrow(TypeError);
});
