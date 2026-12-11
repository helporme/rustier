import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const makeVec = input => __rustier_ffi.__rustier_6b10b8d16ff65958eac3f78846d7cfadcebfd24401f3334d6d91204d0d74bd56((input));

test('exposes an owned vector as an opaque Rust handle', () => {
    const handle = makeVec(42);
    expect(handle.constructor.name).toBe('Rs');
    expect(Array.isArray(handle)).toBe(false);
});
