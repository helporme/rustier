import * as __rustier_ffi from "./runtime.rs";
//@ transformed

import { alloc as allocate, free } from 'rustier';

const buffer = __rustier_ffi.alloc('u8', 64);
__rustier_ffi.free(buffer);
function shadow(allocate) { return allocate('u8', 32); }
