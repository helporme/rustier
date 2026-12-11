//@ run

import { expect, test } from 'vitest';
import { env, rs } from 'rustier';

const run = (callback) => rs`
  struct Guard(JsEnv, JsValue);

  impl Drop for Guard {
    fn drop(&mut self) {
      let callback = self.1.clone();
      let _ = rustier::js!(@{callback}("drop")).at(self.0);
    }
  }

  let callback: JsValue = ${callback};
  let _guard = Guard(${env}, callback.clone());
  js!(return @{callback}("tail"))
`;

test('runs the tail snippet before dropping Rust locals, even when it throws', () => {
    const calls = [];
    const callback = (step) => {
        calls.push(step);
        if (step === 'tail') throw new Error('tail failed');
    };

    expect(() => run(callback)).toThrow(expect.objectContaining({
        name: 'RustError',
        message: 'tail failed',
    }));
    expect(calls).toEqual(['tail', 'drop']);
});
