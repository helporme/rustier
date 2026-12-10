import * as __rustier_ffi from "./runtime.rs";
//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const multipleInputs = (first, second) => __rustier_ffi.__rustier_7262fe9271267fd5312422569d50f08236ab31c7bdae24e125cf4fcfa45e17ed((first), (second));
