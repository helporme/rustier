//@ transformed
//@ run

import { expect, test } from 'vitest';
import { rs as rust } from 'rustier';

test('transforms an imported alias but leaves shadowed tags alone', () => {
    const value = { answer: 42 };
    expect(rust`${value}`).toBe(value);
    function shadow(rust) { return rust`not rust`; }
    expect(shadow(strings => strings[0])).toBe('not rust');
});
