import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const firstInput = (first, second) => __rustier_ffi.__rustier_8a156f23017e77104f25b77d0c0a7683285bfb3b25d60cb2a00191f5f9930b94((first), (second));

test('returns the first input', () => {
    expect(firstInput('first', 'second')).toBe('first');
});
