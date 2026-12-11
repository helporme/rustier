//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const multiline = () => rs`r#"first
  second

third"#.to_owned()`;

test('preserves newlines and spaces in a Rust raw string', () => {
    expect(multiline()).toBe('first\n  second\n\nthird');
});
