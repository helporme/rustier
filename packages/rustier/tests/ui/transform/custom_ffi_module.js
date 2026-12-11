//@ transformed
//@ runtime_path: ./generated/ffi-macros.js
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('executes the interpolated snippet', () => {
    const value = { answer: 42 };
    expect(rs`${value}`).toBe(value);
});
