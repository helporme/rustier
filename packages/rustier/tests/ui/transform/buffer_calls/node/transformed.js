import * as __rustier_ffi from "./runtime.rs";
//@ transformed

import { buffer as allocate, free } from 'rustier';

const buffer = __rustier_ffi.buffer('u8', 64);
__rustier_ffi.free(buffer);
function shadow(allocate) { return allocate('u8', 32); }
