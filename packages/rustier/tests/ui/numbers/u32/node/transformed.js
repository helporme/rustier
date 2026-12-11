import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u32 = input => __rustier_ffi.__rustier_8662bd3e89eeb1ea3f9ff7c6e7952b754249672b1d2a04374939eb2be514ac14((input));

test('preserves the unsigned 32-bit range', () => {
    expect(u32(4294967295)).toBe(4294967295);
    expect(() => u32(4294967296)).toThrow(TypeError);
    expect(() => u32(-1)).toThrow(TypeError);
});
