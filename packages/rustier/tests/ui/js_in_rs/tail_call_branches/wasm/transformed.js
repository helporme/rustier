import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const run = (input, callback) => __rustier_ffi.__rustier_41d78739d8d21c0d0abf40630bdfa0ba8a8f4854192c3f54d53b544c017f4a8f((input), (callback));

test('calls only the selected tail snippet and skips both on an early Rust error', () => {
    const calls = [];
    const callback = (...args) => {
        calls.push(args);
        return args;
    };

    expect(run(0, callback)).toEqual(['zero']);
    expect(run(41, callback)).toEqual(['positive', 42]);
    expect(() => run(-1, callback)).toThrow('negative input');
    expect(calls).toEqual([['zero'], ['positive', 42]]);
});
