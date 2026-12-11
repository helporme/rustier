//@ abi

import { rs } from 'rustier'

export const createHandle = () => rs`[42u32; 1]`
