import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const array = input => __rustier_ffi.__rustier_7d2b3c48de83b71f4f7cf64f7f7373d468fb1573928325eff6ea80052c7f5b48((input));

test('converts a Vec to a JavaScript array', () => {
    expect(array(42)).toEqual([42]);
});
