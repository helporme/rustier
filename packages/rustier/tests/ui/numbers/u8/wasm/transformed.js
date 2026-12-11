import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ runtime
//@ mir
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const u8 = input => __rustier_ffi.__rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa((input));

test('preserves the unsigned 8-bit range', () => {
    expect(u8(0)).toBe(0);
    expect(u8(255)).toBe(255);
    expect(() => u8(256)).toThrow(TypeError);
});
