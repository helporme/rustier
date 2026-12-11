import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u64 = input => __rustier_ffi.__rustier_84e6eb50ccee1370578d0238159b4a4e0d79d3394a07b7d32d5613a3f4606e90((input));

test('preserves the full unsigned 64-bit range', () => {
    const max = (1n << 64n) - 1n;
    expect(u64(max)).toBe(max);
    expect(() => u64(max + 1n)).toThrow(TypeError);
    expect(() => u64(-1n)).toThrow(TypeError);
});
