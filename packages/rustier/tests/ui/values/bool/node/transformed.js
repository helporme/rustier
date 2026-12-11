import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const bool = input => __rustier_ffi.__rustier_ea3081819618f2e004e66e6a9ed9d078961f793fbeb89e979553b8463e9c0239((input));

test('negates a boolean without coercing other types', () => {
    expect(bool(true)).toBe(false);
    expect(bool(false)).toBe(true);
    expect(() => bool(1)).toThrow(TypeError);
});
