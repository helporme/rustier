//@ transformed

import { rs } from 'rustier';
rs`let _ = r#"a\nb"#;`;
const text = `first
second`;
