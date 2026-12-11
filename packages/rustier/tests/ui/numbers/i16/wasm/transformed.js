import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i16 = input => __rustier_ffi.__rustier_eb64009830870c1d2162de0768af9378e995735745f62ecca5cb19c4f495fec5((input));

test('preserves the i16 bounds', () => {
    expect(i16(-32768)).toBe(-32768);
    expect(i16(32767)).toBe(32767);
    expect(() => i16(32768)).toThrow(TypeError);
});
