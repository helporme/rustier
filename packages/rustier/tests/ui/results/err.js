//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const run = () => rs`Err("example error".to_owned())`;

test('reports Err as a RustError', () => {
    expect(run).toThrow(expect.objectContaining({
        name: 'RustError',
        message: 'example error',
    }));
});
