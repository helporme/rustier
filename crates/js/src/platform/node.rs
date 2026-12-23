//! Access to Node-API environments and values.

use super::sealed::Sealed;
use crate::{JsEnv, JsValue};
use rustier_sys::abi::napi_sys::{napi_env, napi_value};

/// Node-API extensions to [`JsEnv`].
pub trait JsEnvExt: Sealed {
    /// Returns the underlying `napi_env` without transferring ownership.
    ///
    /// Use the handle only on the owning JavaScript thread and before
    /// environment cleanup begins.
    fn as_napi_env(&self) -> napi_env;
}

impl JsEnvExt for JsEnv {
    fn as_napi_env(&self) -> napi_env {
        self.as_ref().into_raw() as napi_env
    }
}

/// Node-API extensions to [`JsValue`].
pub trait JsValueExt: Sealed {
    /// Calls `f` with the environment and a local handle to this value.
    ///
    /// The handle scope closes when `f` returns. Do not use the raw
    /// `napi_value` outside the closure. To keep this value, clone the
    /// [`JsValue`]. To retain a different value returned by Node-API, use
    /// [`from_napi_value`](Self::from_napi_value) inside the closure.
    ///
    /// # Panics
    ///
    /// Panics if Node-API cannot open the scope or retrieve the value.
    fn with_napi_value<R>(&self, f: impl FnOnce(napi_env, napi_value) -> R) -> R;

    /// Creates an owned handle to a Node-API value.
    ///
    /// The new handle keeps the value alive after the current handle
    /// scope closes.
    ///
    /// # Panics
    ///
    /// Panics if Node-API cannot create the reference.
    ///
    /// # Safety
    ///
    /// `value` must be a valid `napi_value` in an open handle scope of
    /// `env`. The call must be made on the environment's owning thread
    /// while Node-API calls are permitted.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::{JsValue, platform::node::JsValueExt};
    ///
    /// fn retain(value: &JsValue) -> JsValue {
    ///     let env = value.env();
    ///     value.with_napi_value(|_, raw| {
    ///         // SAFETY: `raw` belongs to `env` and its scope is still open.
    ///         unsafe { JsValue::from_napi_value(env, raw) }
    ///     })
    /// }
    /// ```
    unsafe fn from_napi_value(env: JsEnv, value: napi_value) -> Self;
}

impl JsValueExt for JsValue {
    fn with_napi_value<R>(&self, f: impl FnOnce(napi_env, napi_value) -> R) -> R {
        self.as_ref().with_value(f)
    }

    unsafe fn from_napi_value(env: JsEnv, value: napi_value) -> Self {
        unsafe { rustier_sys::JsValue::from_napi_value(value as usize, env.into()) }.into()
    }
}
