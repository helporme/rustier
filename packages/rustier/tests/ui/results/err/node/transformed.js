import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const run = () => __rustier_ffi.__rustier_7f7732aed4c8ea02a056934132f7a107aac36e286b63850d8e97d7179e5a4b5b();

test('reports Err as a RustError', () => {
    expect(run).toThrow(expect.objectContaining({
        name: 'RustError',
        message: 'example error',
    }));
});
