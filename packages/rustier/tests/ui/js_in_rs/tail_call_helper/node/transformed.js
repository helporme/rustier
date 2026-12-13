import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

const run = (input) => __rustier_ffi.__rustier_3dfb098b9564b51fc876677de8d0264d2e2dc3a4bf0510c699b0861d3b806c25((input));

test('returns the result of a Rust helper that ends in a JavaScript call', () => {
    expect(run(41)).toEqual({ value: 42 });
});
