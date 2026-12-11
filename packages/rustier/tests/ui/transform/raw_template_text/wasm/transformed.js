import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('preserves the raw Rust escape and an ordinary multiline template', () => {
    expect(__rustier_ffi.__rustier_1bb184525aafd86e9475e723072334101686cc83c0eb0b5017bdecdc645567ab()).toBe('a\\nb');
    const text = `first
second`;
    expect(text).toBe('first\nsecond');
});
