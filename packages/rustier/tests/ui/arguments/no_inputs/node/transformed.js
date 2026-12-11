import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const noInputs = () => __rustier_ffi.__rustier_92804905529174fcd5ef87ba5a097930f57f7bd1bfa093e16f11317ba5caab90();

test('converts Rust unit to undefined', () => {
    expect(noInputs()).toBeUndefined();
});
