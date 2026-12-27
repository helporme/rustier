//@ transformed
//@ run

import { format as rs } from 'node:util';
import { expect, test } from 'vitest';

test('leaves a tag imported from another module alone', () => {
    expect(rs`not a Rust macro`).toBe(rs(['not a Rust macro']));
});
