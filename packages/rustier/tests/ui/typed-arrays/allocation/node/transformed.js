import * as __rustier_ffi from "./runtime.rs";
//@ transformed
//@ abi
//@ runtime

import { alloc, free, rs } from 'rustier';

const bytes = __rustier_ffi.alloc('u8', 8);
__rustier_ffi.__rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47((bytes));
__rustier_ffi.free(bytes);
