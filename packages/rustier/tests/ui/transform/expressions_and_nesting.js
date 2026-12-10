//@ transformed

import { rs } from 'rustier';
const café = 1;
rs`let _ = (${(café, other)}, ${condition ? `${café}` : other});`;
rs`${rs`${value}`}`;
