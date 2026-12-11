//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('infers a unit input and preserves the other input', () => {
    const unit = undefined;
    const value = { answer: 42 };
    expect(rs`let _: () = ${unit}; ${value}`).toBe(value);
});
