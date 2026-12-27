import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const makeVec = input => __rustier_ffi.__rustier_70b85e25bc87997382be33e971c76a0fcab03cdbc7458c46654d3e10c5f52159((input));

test('exposes an owned vector as an opaque Rust handle', () => {
    const handle = makeVec(42);
    expect(handle.constructor.name).toBe('Rs');
    expect(Array.isArray(handle)).toBe(false);
});
