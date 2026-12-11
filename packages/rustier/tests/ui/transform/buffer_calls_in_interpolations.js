//@ transformed

import { buffer, free, rs } from 'rustier';

const words = rs`${buffer('u16', 4)}`;
free(words);
