import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const takeLength = handle => __rustier_ffi.__rustier_0c207e5a7b70bfc303a604e766fa7e1ca24f4873eac88fad9b28dd3faf94ba5f((handle));

test('moves the vector out of its handle exactly once', () => {
    const handle = __rustier_ffi.__rustier_1dcdfdde2172a3a93c4eee487f90913a1edaede44b7e27036ba2713a483f18ff();
    expect(takeLength(handle)).toBe(3);
    expect(() => takeLength(handle)).toThrow(/moved/i);
});
