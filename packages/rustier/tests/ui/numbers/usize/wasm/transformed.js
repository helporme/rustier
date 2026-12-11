import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const usize = input => __rustier_ffi.__rustier_70340068d6ab466785cfa7bee8e697cc9efdcdf3cdd3b4fd3c9d476246aa7778((input));

test('round-trips an unsigned pointer-sized BigInt', () => {
    const value = (1n << 32n) - 1n;
    expect(usize(value)).toBe(value);
    expect(() => usize(-1n)).toThrow(TypeError);
    expect(() => usize(1n << 64n)).toThrow(TypeError);
});
