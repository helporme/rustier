//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const run = (input, callback) => rs`
  let input: i32 = ${input};
  let callback: JsValue = ${callback};

  if input < 0 {
    return Err(JsCallError::new("negative input"));
  }
  if input == 0 {
    js!(return @{callback}("zero"))
  } else {
    js!(return @{callback}("positive", @{input + 1}))
  }
`;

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
