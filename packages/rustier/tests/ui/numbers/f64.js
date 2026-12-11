//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const f64 = input => rs`let value: f64 = ${input}; value`;

test('preserves f64 precision', () => {
    expect(f64(1 / 3)).toBe(1 / 3);
    expect(f64(Number.MAX_VALUE)).toBe(Number.MAX_VALUE);
});
