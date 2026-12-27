import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const inputChecks = (unit, number, value) => __rustier_ffi.__rustier_2208e20f2e14c100140ae8fe8a893d1424a4aa445fb00dd53ea64f4cd57d2a67((unit), (number), (value));

test('rejects mismatched inputs and preserves the untyped value', () => {
    const value = {};
    expect(inputChecks(undefined, 2.5, value)).toBe(value);
    expect(inputChecks(null, 2.5, value)).toBe(value);
    expect(() => inputChecks(false, 2.5, value)).toThrow('expected null or undefined');
    expect(() => inputChecks(undefined, '2.5', value)).toThrow('expected number');
});
