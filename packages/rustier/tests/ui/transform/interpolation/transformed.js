import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('evaluates a JavaScript interpolation', () => {
    const value = 'interpolated';
    expect(__rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((value))).toBe(value);
});
