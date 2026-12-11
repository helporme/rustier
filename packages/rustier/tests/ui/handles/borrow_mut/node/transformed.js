import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const push = (handle, input) => __rustier_ffi.__rustier_89f68995cb7d68a3e203f0d8a8fc16fe90d7a3e32c19cd74ffaf9f97b3460a1f((handle), (input));

test('mutates the vector stored in the handle', () => {
    const handle = __rustier_ffi.__rustier_c9f8574ec6d3dbb2dcfc400d616a8e6de48da40f25074940e404df8ae915a4a9();
    expect(push(handle, 42)).toBeUndefined();
    expect(__rustier_ffi.__rustier_6b99cf2039d06fdb4d0865037bb8095f444b44b0eb373bf85b256205c1e9c718((handle))).toBe(42);
});
