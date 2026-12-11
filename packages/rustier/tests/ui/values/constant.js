//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const constant = () => rs`10.0f64`;

test('returns a Rust numeric constant', () => {
    expect(constant()).toBe(10);
});
