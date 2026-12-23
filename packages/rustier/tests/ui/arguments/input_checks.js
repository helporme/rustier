//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const inputChecks = (unit, number, value) => rs`let _: () = ${unit}; let _: f64 = ${number}; ${value}`;

test('rejects mismatched inputs and preserves the untyped value', () => {
    const value = {};
    expect(inputChecks(undefined, 2.5, value)).toBe(value);
    expect(inputChecks(null, 2.5, value)).toBe(value);
    expect(() => inputChecks(false, 2.5, value)).toThrow('expected null or undefined');
    expect(() => inputChecks(undefined, '2.5', value)).toThrow('expected number');
});
