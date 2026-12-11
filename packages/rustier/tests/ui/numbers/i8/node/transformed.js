import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const i8 = input => __rustier_ffi.__rustier_2f6349ad419e7a02ac7992dcadba7b82c716454108e6607a36cf62af2e5bae39((input));

test('preserves the i8 bounds', () => {
    expect(i8(-128)).toBe(-128);
    expect(i8(127)).toBe(127);
    expect(() => i8(128)).toThrow(TypeError);
});
