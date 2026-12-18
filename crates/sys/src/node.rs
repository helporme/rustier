use crate::{JsEnv, JsHandleError, JsValue};
use napi_sys::{
    Status, napi_close_handle_scope, napi_env, napi_get_and_clear_last_exception,
    napi_handle_scope, napi_is_exception_pending, napi_open_handle_scope, napi_status,
};

pub struct HandleScope {
    env: JsEnv,
    raw: napi_handle_scope,
}

impl HandleScope {
    pub(crate) fn open(js: JsEnv) -> Self {
        let env = js.into_raw() as napi_env;
        let raw = call(|out| unsafe { napi_open_handle_scope(env, out) });
        Self { env: js, raw }
    }

    #[inline]
    pub fn with<T>(env: JsEnv, call: impl FnOnce(&Self) -> T) -> T {
        call(&Self::open(env))
    }

    #[inline]
    pub fn number(&self, n: f64) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_create_double(self.env.into_raw() as napi_env, n, out) })
    }

    pub fn boolean(&self, b: bool) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_get_boolean(self.env.into_raw() as napi_env, b, out) })
    }

    pub fn undefined(&self) -> napi_sys::napi_value {
        call(|out| unsafe { napi_sys::napi_get_undefined(self.env.into_raw() as napi_env, out) })
    }

    pub fn string(&self, s: &str) -> napi_sys::napi_value {
        call(|out| unsafe {
            napi_sys::napi_create_string_utf8(
                self.env.into_raw() as napi_env,
                s.as_ptr().cast(),
                s.len() as isize,
                out,
            )
        })
    }

    pub fn buffer(&self, bytes: &[u8]) -> Result<napi_sys::napi_value, JsHandleError> {
        checked(self.env, |out| unsafe {
            napi_sys::napi_create_buffer_copy(
                self.env.into_raw() as napi_env,
                bytes.len(),
                bytes.as_ptr().cast(),
                std::ptr::null_mut(),
                out,
            )
        })
        .map_err(Into::into)
    }

    pub fn value(&self, value: &JsValue) -> Result<napi_sys::napi_value, JsHandleError> {
        if value.env() != self.env {
            return Err(JsHandleError::Message(
                "JsValue belongs to another JavaScript environment",
            ));
        }
        Ok(value.value(self.env.into_raw() as napi_env))
    }
}

impl Drop for HandleScope {
    fn drop(&mut self) {
        unsafe {
            napi_close_handle_scope(self.env.into_raw() as napi_env, self.raw);
        }
    }
}

pub fn checked<T: Default>(
    js: JsEnv,
    operation: impl FnOnce(*mut T) -> napi_status,
) -> Result<T, JsValue> {
    let mut output = T::default();
    let status = operation(&mut output);

    if status == Status::napi_ok {
        return Ok(output);
    }

    let env = js.into_raw() as napi_env;
    let pending = call(|result| unsafe { napi_is_exception_pending(env, result) });

    if pending {
        let exception = call(|result| unsafe { napi_get_and_clear_last_exception(env, result) });

        return Err(unsafe { JsValue::from_napi_value(exception as usize, js) });
    }

    if status == Status::napi_no_external_buffers_allowed {
        return Err(JsValue::type_error(
            js,
            "external buffers are not supported",
        ));
    }

    Err(JsValue::type_error(
        js,
        &format!("Node-API operation failed with status {status}"),
    ))
}

pub fn call<T: Default>(operation: impl FnOnce(*mut T) -> napi_status) -> T {
    let mut output = T::default();
    let status = operation(&mut output);

    if status != Status::napi_ok {
        panic!("Node-API operation failed with status {status}");
    }

    output
}
