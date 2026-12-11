//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('preserves evaluation order and nested interpolations', () => {
    const evaluated = [];
    const café = () => evaluated.push('café');
    const other = () => evaluated.push('other');
    const condition = true;
    const value = { answer: 42 };
    rs`let _ = (${(café(), other())}, ${condition ? `${café()}` : other()});`;
    expect(evaluated).toEqual(['café', 'other', 'café']);
    expect(rs`${rs`${value}`}`).toBe(value);
});
