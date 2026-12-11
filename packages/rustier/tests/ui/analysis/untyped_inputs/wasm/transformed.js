import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('passes untyped inputs without coercing them', () => {
    const first = 1;
    const second = { answer: 42 };
    expect(__rustier_ffi.__rustier_d4fbc2852a382f8303dc46c1ad58a85416565d5f1d16bc8f660f37d27a1cca65((first), (second))).toBe(second);
});
