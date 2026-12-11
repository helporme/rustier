import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const u16 = input => __rustier_ffi.__rustier_57f3858544e62c874e5682973ba129d13eaa973a44e77a17f1b8ca808bb8ffeb((input));

test('preserves the unsigned 16-bit range', () => {
    expect(u16(65535)).toBe(65535);
    expect(() => u16(65536)).toThrow(TypeError);
    expect(() => u16(-1)).toThrow(TypeError);
});
