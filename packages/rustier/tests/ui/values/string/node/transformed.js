import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const string = input => __rustier_ffi.__rustier_3affb54f83521dda01e1b131f860e01d30ac0be2f52fc0fa46f24269622c3522((input));

test('round-trips Unicode and embedded NUL', () => {
    expect(string('héllo\0🦀')).toBe('héllo\0🦀');
    expect(() => string(1)).toThrow(TypeError);
});
