//@ transformed
//@ abi

import { buffer, free, rs } from 'rustier';

const bytes = buffer('u8', 8);
rs`let bytes: JsValue = ${bytes}; drop(bytes);`;
free(bytes);
