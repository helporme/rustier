//@ platform: wasm, node
//@ transformed
//@ abi
//@ run

import { expect, test } from 'vitest';
import { rs } from 'rustier';

export const [x, y] = rs`
  let input: u32 = ${10};
  js!(return [@{input}, @{input}])
`;

test('destructures the array constructed by a tail JavaScript call', () => {
    expect([x, y]).toEqual([10, 10]);
});
