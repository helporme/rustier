//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('passes untyped inputs without coercing them', () => {
    const first = 1;
    const second = { answer: 42 };
    expect(rs`let first = ${first}; let second = ${second}; second`).toBe(second);
});
