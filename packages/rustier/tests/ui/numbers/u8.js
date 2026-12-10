//@ platform: wasm, node
//@ transformed
//@ abi
//@ runtime
//@ mir

import { rs } from 'rustier';

rs`let x: u8 = ${0}; x`;
