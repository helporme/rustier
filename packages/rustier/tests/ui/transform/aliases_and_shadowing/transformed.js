import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs as rust } from 'rustier';

test('transforms an imported alias but leaves shadowed tags alone', () => {
    const value = { answer: 42 };
    expect(__rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((value))).toBe(value);
    function shadow(rust) { return rust`not rust`; }
    expect(shadow(strings => strings[0])).toBe('not rust');
});
