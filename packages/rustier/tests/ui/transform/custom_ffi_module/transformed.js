import * as __rustier_ffi from "./generated/ffi-macros.js";
//@ transformed
//@ runtime_path: ./generated/ffi-macros.js
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('executes the interpolated snippet', () => {
    const value = { answer: 42 };
    expect(__rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((value))).toBe(value);
});
