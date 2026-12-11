//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const f32 = input => rs`let value: f32 = ${input}; value`;

test('rounds to f32 precision and rejects out-of-range values', () => {
    expect(f32(1 / 3)).toBe(Math.fround(1 / 3));
    expect(() => f32(Number.MAX_VALUE)).toThrow(TypeError);
});
