import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => __rustier_ffi.__rustier_9ed776edc4791e307cae7f1a7baf0bbae76b642a61527ab891e3ecec77224eb1();

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
