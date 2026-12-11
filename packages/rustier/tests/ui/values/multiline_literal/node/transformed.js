import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const multiline = () => __rustier_ffi.__rustier_f33ed3994301417d69750ecfdd5e29292e14d12fe8d80a7d39a029c954c7f27a();

test('preserves newlines and spaces in a Rust raw string', () => {
    expect(multiline()).toBe('first\n  second\n\nthird');
});
