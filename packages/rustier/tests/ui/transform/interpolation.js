//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('evaluates a JavaScript interpolation', () => {
    const value = 'interpolated';
    expect(rs`${value}`).toBe(value);
});
