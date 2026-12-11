//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const interpolation = input => rs`${input}`;

test('preserves JavaScript object identity', () => {
    const value = {};
    expect(interpolation(value)).toBe(value);
});
