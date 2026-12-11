//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

export const makeNumber = () => rs`let env: JsEnv = ${env}; JsValue::number(env, 42)`;

test('creates a number in the current JavaScript environment', () => {
    expect(makeNumber()).toBe(42);
});
