import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => __rustier_ffi.__rustier_ec86a2ae8f44c684c7219ca7808ade0abc80149fe51b5fa8028ab334fffdf761();

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
