//@ source_type: tsx
//@ transformed

import { rs as rust } from 'rustier';
import type { rs } from 'rustier';
const x: number = 1;
const view = <div>{rust`${x}`}</div>;
rs`not a value import`;
