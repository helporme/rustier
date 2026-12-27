import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const array = input => __rustier_ffi.__rustier_545d91c00049c95082ab1cb1b6da5a6a73342dcf00480e0f529d6d7169033476((input));

test('converts a Vec to a JavaScript array', () => {
    expect(array(42)).toEqual([42]);
});
