import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => __rustier_ffi.__rustier_b37986d85421c4a48ce103eefa91049770b5eb191baab3c2c76fc650760f3256();

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
