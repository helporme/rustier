//@ manifest
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('builds a working bridge with the local runtime', () => {
    expect(rs`()`).toBeUndefined();
});
