use rustier_sys::js as js_imp;

/// A non-owning handle to a JavaScript environment.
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
