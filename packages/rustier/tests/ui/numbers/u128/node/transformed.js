import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u128 = input => __rustier_ffi.__rustier_65db7362223659b06067f9e4a5dfcb10c722b26a602aabdb1aa707c7fa714edf((input));

test('preserves the full unsigned 128-bit range', () => {
    const max = (1n << 128n) - 1n;
    expect(u128(max)).toBe(max);
    expect(() => u128(max + 1n)).toThrow(TypeError);
    expect(() => u128(-1n)).toThrow(TypeError);
});
