import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const array = input => __rustier_ffi.__rustier_030003ff12318a317ca57323256a351bef68b13746a54e1110f8602a5133c68a((input));

test('converts a Vec to a JavaScript array', () => {
    expect(array(42)).toEqual([42]);
});
