//@ transformed
//@ abi
//@ runtime

import { alloc, free, rs } from 'rustier';

const bytes = alloc('u8', 8);
rs`let bytes: JsValue = ${bytes}; bytes.discard();`;
free(bytes);
