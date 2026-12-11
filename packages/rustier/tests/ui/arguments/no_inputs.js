//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const noInputs = () => rs`()`;

test('converts Rust unit to undefined', () => {
    expect(noInputs()).toBeUndefined();
});
