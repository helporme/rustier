//@ transformed

import { rs as rust } from 'rustier';
rust`${value}`;
function shadow(rust) { return rust`not rust`; }
