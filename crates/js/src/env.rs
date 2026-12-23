use rustier_sys::js as js_imp;

/// A handle to the environment in which JavaScript runs.
///
/// Obtain it from [`JsValue::env`](crate::JsValue::env) or accept it from
/// the caller. All values in a call must belong to the same environment.
///
/// Copying a `JsEnv` does not keep the environment alive. Use it only on
/// the thread that owns the environment.
///
/// # Examples
///
/// In an `rs` template, interpolate `env` from the `rustier` package to
/// pass the current environment to a Rust function:
///
/// ```js
/// import { env, rs } from 'rustier'
///
/// const point = rs`my_crate::point(${env}, 3, 7)`
/// ```
///
/// Creating a value in the same environment as another value:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsValue, js};
///
/// fn empty_string(value: &JsValue) -> Result<JsValue, JsError> {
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
