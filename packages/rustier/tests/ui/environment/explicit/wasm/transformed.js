import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => __rustier_ffi.__rustier_973d55c0b37dc3e01fa5ef7939408a46bd5ed0bc2121c43c39c809b6a57e8c8c();

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
