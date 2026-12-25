use rustier::{JsError, JsEnv, JsRef, js};

pub fn nested_rs(env: JsEnv) -> Result<JsRef, JsError> {
    js!(return rs`1u32`).at(env)
}
