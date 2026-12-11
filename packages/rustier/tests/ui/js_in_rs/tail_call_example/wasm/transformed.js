import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const [x, y] = __rustier_ffi.__rustier_dfb15f1cd47c7a586050a9d919d5cffda4b980dec46fdfe786fd305f66ce32a0((10));

test('destructures the array constructed by a tail JavaScript call', () => {
    expect([x, y]).toEqual([10, 10]);
});
