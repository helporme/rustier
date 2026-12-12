use crate::sys::js as js_imp;

/// A non-owning handle to a JavaScript environment.
#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv {
    pub(crate) inner: js_imp::JsEnv,
}
