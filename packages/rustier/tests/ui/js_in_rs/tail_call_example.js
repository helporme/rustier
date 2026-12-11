//@ platform: wasm, node
//@ transformed
//@ abi

import { rs, env } from 'rustier';

export const [x,y] = rs`
  js!(return [@{1}, @{2}]).at(${env})
`;
