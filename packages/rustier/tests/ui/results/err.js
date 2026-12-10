//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const run = () => rs`Err("example error".to_owned())`;
