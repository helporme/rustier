//@ transformed
//@ abi_target

import { rs } from 'rustier';

rs`let _: () = ${unit}; ${value}`;
