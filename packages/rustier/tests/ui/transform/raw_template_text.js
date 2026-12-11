//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('preserves the raw Rust escape and an ordinary multiline template', () => {
    expect(rs`r#"a\nb"#.to_owned()`).toBe('a\\nb');
    const text = `first
second`;
    expect(text).toBe('first\nsecond');
});
