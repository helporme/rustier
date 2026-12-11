import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

test('preserves evaluation order and nested interpolations', () => {
    const evaluated = [];
    const café = () => evaluated.push('café');
    const other = () => evaluated.push('other');
    const condition = true;
    const value = { answer: 42 };
    __rustier_ffi.__rustier_6af2b88c5fc94fa1fb1ffe2e477df38eaa7dd9dde68e55113d79f21121cc2a39(((café(), other())), (condition ? `${café()}` : other()));
    expect(evaluated).toEqual(['café', 'other', 'café']);
    expect(__rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((__rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((value))))).toBe(value);
});
