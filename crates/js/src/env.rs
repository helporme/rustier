use rustier_sys::js as js_imp;

/// A handle to the environment in which JavaScript runs.
///
/// Copying this handle neither creates a new environment nor keeps the
/// current one alive. Use it on the thread that owns the environment.
/// Values from different environments cannot be used in the same call.
///
/// # Examples
///
/// Creating a value in the same environment as another value:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsCallError, JsValue, js};
///
/// fn empty_string(value: &JsValue) -> Result<JsValue, JsCallError> {
///     js!(return "").at(value.env())
/// }
/// ```
#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv {
    inner: js_imp::JsEnv,
}

impl From<js_imp::JsEnv> for JsEnv {
    fn from(inner: js_imp::JsEnv) -> Self {
        Self { inner }
    }
}

impl From<JsEnv> for js_imp::JsEnv {
    fn from(env: JsEnv) -> Self {
        env.inner
    }
}

impl AsRef<js_imp::JsEnv> for JsEnv {
    fn as_ref(&self) -> &js_imp::JsEnv {
        &self.inner
    }
}
