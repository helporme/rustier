//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const firstInput = (first, second) => rs`let first = ${first}; let second = ${second}; first`;

test('returns the first input', () => {
    expect(firstInput('first', 'second')).toBe('first');
});
