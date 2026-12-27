import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

const run = (input) => __rustier_ffi.__rustier_0ece23f247759d4a25de423cb9209b45b21bcfc493e415a4ff946773fa930751((input));

test('returns the result of a Rust helper that ends in a JavaScript call', () => {
    expect(run(41)).toEqual({ value: 42 });
});
