//@ transformed

import { buffer as allocate, free } from 'rustier';

const buffer = allocate('u8', 64);
free(buffer);
function shadow(allocate) { return allocate('u8', 32); }
