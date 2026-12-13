use rustier::{JsError, JsEnv, JsValue, js};

pub fn nested_rs(env: JsEnv) -> Result<JsValue, JsError> {
    js!(return rs`1u32`).at(env)
}
