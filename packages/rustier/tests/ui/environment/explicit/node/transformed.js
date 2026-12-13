import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => __rustier_ffi.__rustier_8914aad32888b4031abfa3ee7e7e7b6f44feca0ed2bb34f4881268a1e26988b5();

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
