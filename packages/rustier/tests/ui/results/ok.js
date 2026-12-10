//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const run = () => rs`Ok(20u32)`;
