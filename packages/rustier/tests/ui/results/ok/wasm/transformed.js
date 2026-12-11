import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const run = () => __rustier_ffi.__rustier_395de53abf492fff7083cc90534229c1825096fca55564644a2953980309e38e();

test('unwraps the Ok value for JavaScript', () => {
    expect(run()).toBe(20);
});
