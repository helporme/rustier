#!/usr/bin/env node
import * as __rustier_ffi_ from "./runtime.rs";
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('does not shadow the caller’s binding after the shebang', () => {
    const __rustier_ffi = 1;
    expect(__rustier_ffi_.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((__rustier_ffi))).toBe(1);
});
