//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const bool = input => rs`let value: bool = ${input}; !value`;

test('negates a boolean without coercing other types', () => {
    expect(bool(true)).toBe(false);
    expect(bool(false)).toBe(true);
    expect(() => bool(1)).toThrow(TypeError);
});
