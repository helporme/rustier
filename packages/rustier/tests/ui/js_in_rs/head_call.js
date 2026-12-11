//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

const run = (offset, callback) => rs`
  let offset: u32 = ${offset};
  let callback: JsValue = ${callback};
  let value = js!(return @{callback}())?;
  let number = value.as_u32().ok_or_else(|| JsCallError::new("expected u32"))?;
  Ok::<u32, JsCallError>(number + offset)
`;

test('uses the head snippet result in Rust and propagates a JavaScript error', () => {
    expect(run(1, () => 41)).toBe(42);
    expect(() => run(1, () => '41')).toThrow('expected u32');
    expect(() => run(1, () => { throw new Error('head failed'); })).toThrow('head failed');
});

test('validates incoming arguments before running the head snippet', () => {
    let called = false;
    expect(() => run('1', () => { called = true; })).toThrow('expected number');
    expect(called).toBe(false);
});
