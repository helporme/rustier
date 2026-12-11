//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('returns undefined without interpolations', () => {
    expect(rs`()`).toBeUndefined();
});
