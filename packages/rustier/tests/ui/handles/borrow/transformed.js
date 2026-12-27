import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const length = handle => __rustier_ffi.__rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab((handle));

test('borrows a vector without consuming its handle', () => {
    const handle = __rustier_ffi.__rustier_1dcdfdde2172a3a93c4eee487f90913a1edaede44b7e27036ba2713a483f18ff();
    expect(length(handle)).toBe(3);
    expect(length(handle)).toBe(3);
});
