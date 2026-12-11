import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const run = (input, callback) => __rustier_ffi.__rustier_fc89d104640f8179ebe22a124e41dd2a29b8e834181efd27234deac9f6e3e248((input), (callback));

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
