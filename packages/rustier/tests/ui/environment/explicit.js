//@ platform: wasm, node
//@ transformed
//@ abi_target

import { env, rs } from 'rustier';

export const makeNumber = () => rs`let env: JsEnv = ${env}; env.new_number(42.0)`;
