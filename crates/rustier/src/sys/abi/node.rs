use super::TransportError;
use crate::sys::js::{JsEnv, JsValue};
pub use napi_sys;
use napi_sys::{
    Status, ValueType, napi_call_function, napi_close_handle_scope, napi_create_reference,
    napi_create_string_utf8, napi_create_type_error, napi_delete_reference, napi_env,
    napi_get_and_clear_last_exception, napi_get_reference_value, napi_get_undefined,
    napi_handle_scope, napi_is_exception_pending, napi_open_handle_scope, napi_ref, napi_status,
    napi_typeof,
};
use std::{ffi::c_void, ptr};

/// # Safety
/// `env` must be the current environment and `data` its registered callback data.
pub unsafe fn env_from_raw(env: napi_env, data: *mut c_void) -> crate::JsEnv {
    crate::JsEnv {
        inner: unsafe { JsEnv::from_raw(env, data) },
    }
}

/// # Safety
/// `env` must be live and on its owning JavaScript thread.
pub unsafe fn allocate_static_data<T: 'static>(
    env: napi_env,
    state: T,
) -> Result<*mut c_void, napi_status> {
    unsafe { JsEnv::allocate_static_data(env, state) }
}

/// # Safety
/// The borrow must end before environment cleanup.
pub unsafe fn static_data<T: 'static>(env: &crate::JsEnv) -> Option<&T> {
    unsafe { env.inner.static_data() }
}

pub fn throw_error(env: crate::JsEnv, error: TransportError) {
    env.inner.throw_error(error);
}

/// # Safety
/// The current scope must belong to `value`'s environment and outlive the result.
pub unsafe fn into_napi_value(value: crate::JsValue) -> napi_sys::napi_value {
    unsafe { value.inner.into_napi_value() as napi_sys::napi_value }
}

pub fn allocate_buffer(
    env: crate::JsEnv,
    kind: u32,
    len: usize,
) -> Result<crate::JsValue, TransportError> {
    let kind =
        crate::JsBufferKind::from_raw(kind).ok_or(TransportError::Static("invalid buffer kind"))?;
    let inner = crate::sys::buffer::JsBuffer::new(env.inner, kind, len)
        .and_then(|mut buffer| buffer.as_js_handle(env.inner))
        .map_err(|error| TransportError::Dynamic(crate::JsCallError::from(error).to_string()))?;
    Ok(crate::JsValue { inner })
}

/// # Safety
/// No Rust borrow or JavaScript alias may access the storage after release.
pub unsafe fn free_buffer(value: crate::JsValue) -> Result<(), TransportError> {
    if let Some(buffer) = crate::sys::buffer::JsBuffer::from_js_handle(value.inner) {
        unsafe { buffer.free() }.map_err(|error| {
            TransportError::Dynamic(crate::JsCallError::from(error).to_string())
        })?;
    }
    Ok(())
}

/// A strong reference to a generated JavaScript function, bound once per addon.
pub struct NodeFunction {
    raw: napi_ref,
    env: JsEnv,
}

impl NodeFunction {
    /// Roots `value` directly as a function, without a JavaScript wrapper object.
    pub fn bind(value: crate::JsValue) -> Result<Self, TransportError> {
        value.inner.with_value(|env, function| {
            if call(|out| unsafe { napi_typeof(env, function, out) }) != ValueType::napi_function {
                return Err(TransportError::Static(
                    "Expected a JavaScript function import",
                ));
            }
            let raw = call(|out| unsafe { napi_create_reference(env, function, 1, out) });
            Ok(Self {
                raw,
                env: value.inner.env(),
            })
        })
    }

    /// Calls the bound function with `undefined` as its receiver. The raw
    /// function and argument values live only within this call's handle scope.
    pub fn call<const N: usize>(
        &self,
        args: [crate::JsValue; N],
    ) -> Result<crate::JsValue, crate::JsCallError> {
        let env = self.env.into_raw() as napi_env;
        let _scope = HandleScope {
            env,
            raw: call(|out| unsafe { napi_open_handle_scope(env, out) }),
        };
        let mut raw = [ptr::null_mut(); N];
        for (slot, arg) in raw.iter_mut().zip(&args) {
            if arg.inner.env() != self.env {
                return Err(crate::JsCallError::new(
                    "JsValue belongs to another JavaScript environment",
                ));
            }
            *slot = arg.inner.value(env);
        }
        let function = call(|out| unsafe { napi_get_reference_value(env, self.raw, out) });
        let this = call(|out| unsafe { napi_get_undefined(env, out) });
        let result = checked(self.env, |out| unsafe {
            napi_call_function(env, this, function, N, raw.as_ptr(), out)
        })
        .map_err(|inner| crate::JsValue { inner })?;
        Ok(crate::JsValue {
            inner: unsafe { JsValue::from_napi_value(result as usize, self.env) },
        })
    }
}

impl Drop for NodeFunction {
    fn drop(&mut self) {
        unsafe { napi_delete_reference(self.env.into_raw() as napi_env, self.raw) };
    }
}

pub(in crate::sys) struct HandleScope {
    pub(in crate::sys) env: napi_env,
    pub(in crate::sys) raw: napi_handle_scope,
}

impl Drop for HandleScope {
    fn drop(&mut self) {
        unsafe {
            napi_close_handle_scope(self.env, self.raw);
        }
    }
}

fn property_error(js: JsEnv, message: &str) -> JsValue {
    JsValue::new(js, |env, output| {
        let message = call(|result| unsafe {
            napi_create_string_utf8(env, message.as_ptr().cast(), message.len() as isize, result)
        });

        unsafe { napi_create_type_error(env, ptr::null_mut(), message, output) }
    })
}

pub(in crate::sys) fn checked<T: Default>(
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
        return Err(property_error(js, "external buffers are not supported"));
    }

    Err(property_error(
        js,
        &format!("Node-API operation failed with status {status}"),
    ))
}

pub(in crate::sys) fn call<T: Default>(operation: impl FnOnce(*mut T) -> napi_status) -> T {
    let mut output = T::default();
    let status = operation(&mut output);

    if status != Status::napi_ok {
        panic!("Node-API operation failed with status {status}");
    }

    output
}
