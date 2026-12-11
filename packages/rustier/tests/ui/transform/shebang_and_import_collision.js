#!/usr/bin/env node
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('does not shadow the caller’s binding after the shebang', () => {
    const __rustier_ffi = 1;
    expect(rs`${__rustier_ffi}`).toBe(1);
});
