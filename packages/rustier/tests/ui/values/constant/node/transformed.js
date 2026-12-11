import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const constant = () => __rustier_ffi.__rustier_591be893cec9f08423beec3b745059a87a5b2595c134411ea21fd2b0755023cf();

test('returns a Rust numeric constant', () => {
    expect(constant()).toBe(10);
});
