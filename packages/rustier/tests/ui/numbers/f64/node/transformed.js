import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const f64 = input => __rustier_ffi.__rustier_b461c4a78b7e20c9f170169884d626a71cc3316b7cd813fd51f83d8432d9eab0((input));

test('preserves f64 precision', () => {
    expect(f64(1 / 3)).toBe(1 / 3);
    expect(f64(Number.MAX_VALUE)).toBe(Number.MAX_VALUE);
});
