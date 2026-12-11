//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const run = () => rs`Ok(20u32)`;

test('unwraps the Ok value for JavaScript', () => {
    expect(run()).toBe(20);
});
