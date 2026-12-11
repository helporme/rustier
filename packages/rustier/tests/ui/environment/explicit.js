//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => rs`let env: JsEnv = ${env}; env.new_number(42.0)`;

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
