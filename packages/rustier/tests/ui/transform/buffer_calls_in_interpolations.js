//@ transformed

import { alloc, free, rs } from 'rustier';

const buffer = rs`${alloc('u16', 4)}`;
free(buffer);
