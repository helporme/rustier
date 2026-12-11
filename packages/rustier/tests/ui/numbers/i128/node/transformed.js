import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i128 = input => __rustier_ffi.__rustier_a8a0db77f7bd009567fd70e7fbbb3ee1bdbedb162dd85c77069d36af38039002((input));

test('preserves signed 128-bit BigInts', () => {
    const min = -(1n << 127n);
    expect(i128(min)).toBe(min);
    expect(i128(min + 1n)).toBe(min + 1n);
    expect(() => i128(min - 1n)).toThrow(TypeError);
});
