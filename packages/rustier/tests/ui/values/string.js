//@ platform: wasm, node
//@ transformed
//@ abi_target
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const string = input => rs`let value: std::string::String = ${input}; value`;

test('round-trips Unicode and embedded NUL', () => {
    expect(string('héllo\0🦀')).toBe('héllo\0🦀');
    expect(() => string(1)).toThrow(TypeError);
});
