import * as __rustier_ffi from "./runtime.rs";
//@ transformed

import { alloc, free, rs } from 'rustier';

const buffer = __rustier_ffi.__rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d((__rustier_ffi.alloc('u16', 4)));
__rustier_ffi.free(buffer);
