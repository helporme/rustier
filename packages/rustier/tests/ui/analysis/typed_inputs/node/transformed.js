import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('infers a unit input and preserves the other input', () => {
    const unit = undefined;
    const value = { answer: 42 };
    expect(__rustier_ffi.__rustier_5771e43e9b55509d65b25021e2b22fb54905c5472c48000616f99938d3d96be3((unit), (value))).toBe(value);
});
