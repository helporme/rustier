import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const f32 = input => __rustier_ffi.__rustier_b0bd5aa85fa4fb9a4339717951a0ceaac1fc904c601e74eb22e4cdf842850c91((input));

test('rounds to f32 precision and rejects out-of-range values', () => {
    expect(f32(1 / 3)).toBe(Math.fround(1 / 3));
    expect(() => f32(Number.MAX_VALUE)).toThrow(TypeError);
});
