//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const noInputs = () => rs`()`;
