import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

const run = (input) => __rustier_ffi.__rustier_819352a3f6c70257b733931acec8b7af56439652985d88079747152a49c84ec8((input));

test('returns the result of a Rust helper that ends in a JavaScript call', () => {
    expect(run(41)).toEqual({ value: 42 });
});
