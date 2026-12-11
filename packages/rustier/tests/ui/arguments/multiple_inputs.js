//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const multipleInputs = (first, second) => rs`let left = ${first}; let right = ${second}; let _ = left; right`;

test('returns the second input', () => {
    expect(multipleInputs('first', 'second')).toBe('second');
});
