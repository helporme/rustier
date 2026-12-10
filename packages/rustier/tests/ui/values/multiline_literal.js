//@ platform: wasm, node
//@ transformed
//@ abi_target

import { rs } from 'rustier';

export const multiline = () => rs`let _ = r#"first
second"#;`;
