//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

const run = (input) => rs`
  fn make_object(env: JsEnv, input: u32) -> Result<JsValue, JsCallError> {
    rustier::js!(return { value: @{input} }).at(env)
  }

  let input: u32 = ${input};
  make_object(${env}, input + 1)
`;

test('returns the result of a Rust helper that ends in a JavaScript call', () => {
    expect(run(41)).toEqual({ value: 42 });
});
