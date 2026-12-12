use super::sealed::Sealed;
use crate::{JsEnv, JsValue};
use napi_sys::{napi_env, napi_value};

/// Node-API interoperability for JavaScript environments.
pub trait JsEnvExt: Sealed {
    /// Borrows the Node environment on its owning JavaScript thread.
    fn as_napi_env(&self) -> napi_env;
}

impl JsEnvExt for JsEnv {
    fn as_napi_env(&self) -> napi_env {
        self.inner.into_raw() as napi_env
    }
}

/// Node-API interoperability for JavaScript values.
pub trait JsValueExt: Sealed {
    /// The raw value is valid only for the duration of `f`.
    fn with_napi_value<R>(&self, f: impl FnOnce(napi_env, napi_value) -> R) -> R;

    /// # Safety
    /// `value` must be a live value in an open scope of `env` on its owning thread.
    unsafe fn from_napi_value(env: JsEnv, value: napi_value) -> Self;
}

impl JsValueExt for JsValue {
    fn with_napi_value<R>(&self, f: impl FnOnce(napi_env, napi_value) -> R) -> R {
        self.inner.with_value(f)
    }

    unsafe fn from_napi_value(env: JsEnv, value: napi_value) -> Self {
        Self {
            inner: unsafe { crate::sys::js::JsValue::from_napi_value(value as usize, env.inner) },
        }
    }
}
