import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const length = handle => __rustier_ffi.__rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab((handle));

test('borrows a vector without consuming its handle', () => {
    const handle = __rustier_ffi.__rustier_5f05daa3cd50ec47bb6f8a4d88560d25a1ec6a0106952bffc105046024a6a51e();
    expect(length(handle)).toBe(3);
    expect(length(handle)).toBe(3);
});
