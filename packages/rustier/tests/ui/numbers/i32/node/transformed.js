import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i32 = input => __rustier_ffi.__rustier_cc08eb161d6c24a9d1b99e24d0543b404a5b6611ef75012e6204202068c32ef5((input));

test('preserves the i32 bounds', () => {
    expect(i32(-2147483648)).toBe(-2147483648);
    expect(i32(2147483647)).toBe(2147483647);
    expect(() => i32(2147483648)).toThrow(TypeError);
});
