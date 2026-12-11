import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i64 = input => __rustier_ffi.__rustier_f3d703e0c77b881696116c5d5f2594b67331d0d428b5297d078d09a52d1687c0((input));

test('preserves signed 64-bit BigInts', () => {
    const min = -(1n << 63n);
    expect(i64(min)).toBe(min);
    expect(i64(-1n)).toBe(-1n);
    expect(() => i64(min - 1n)).toThrow(TypeError);
});
