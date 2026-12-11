import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const takeLength = handle => __rustier_ffi.__rustier_1d04fa7c78bfa6cb59efb896abbdfd0978abc3183bacc4edd1e4513fc8ea4554((handle));

test('moves the vector out of its handle exactly once', () => {
    const handle = __rustier_ffi.__rustier_5f05daa3cd50ec47bb6f8a4d88560d25a1ec6a0106952bffc105046024a6a51e();
    expect(takeLength(handle)).toBe(3);
    expect(() => takeLength(handle)).toThrow(/moved/i);
});
