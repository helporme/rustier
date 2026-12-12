use super::TransportError;
use crate::{JsBuffer, JsBufferKind, JsEnv, JsHandleError, JsValue};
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
pub unsafe fn env_from_raw(env: napi_env, data: *mut c_void) -> JsEnv {
    unsafe { JsEnv::from_raw(env, data) }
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
pub unsafe fn static_data<T: 'static>(env: &JsEnv) -> Option<&T> {
    unsafe { env.static_data() }
}

pub fn throw_error(env: JsEnv, error: TransportError) {
    env.throw_error(error);
}

/// # Safety
/// The current scope must belong to `value`'s environment and outlive the result.
pub unsafe fn into_napi_value(value: JsValue) -> napi_sys::napi_value {
    unsafe { value.into_napi_value() as napi_sys::napi_value }
}

pub fn allocate_buffer(env: JsEnv, kind: u32, len: usize) -> Result<JsValue, JsHandleError> {
    let kind = JsBufferKind::from_raw(kind).ok_or(JsHandleError::Message("invalid buffer kind"))?;
    JsBuffer::new(env, kind, len)?.as_js_handle(env)
}

/// # Safety
/// No Rust borrow or JavaScript alias may access the storage after release.
pub unsafe fn free_buffer(value: JsValue) -> Result<(), JsHandleError> {
    if let Some(buffer) = JsBuffer::from_js_handle(value) {
        unsafe { buffer.free()? };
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
    pub fn bind(value: JsValue) -> Result<Self, TransportError> {
        value.with_value(|env, function| {
            if call(|out| unsafe { napi_typeof(env, function, out) }) != ValueType::napi_function {
                return Err(TransportError::Static(
                    "Expected a JavaScript function import",
                ));
            }
            let raw = call(|out| unsafe { napi_create_reference(env, function, 1, out) });
            Ok(Self {
                raw,
                env: value.env(),
            })
        })
    }

    /// Calls the bound function with `undefined` as its receiver. The raw
    /// function and argument values live only within this call's handle scope.
    pub fn call<const N: usize>(&self, args: [JsValue; N]) -> Result<JsValue, JsHandleError> {
        let env = self.env.into_raw() as napi_env;
        let _scope = HandleScope {
            env,
            raw: call(|out| unsafe { napi_open_handle_scope(env, out) }),
        };
        let mut raw = [ptr::null_mut(); N];
        for (slot, arg) in raw.iter_mut().zip(&args) {
            if arg.env() != self.env {
                return Err(JsHandleError::Message(
                    "JsValue belongs to another JavaScript environment",
                ));
            }
            *slot = arg.value(env);
        }
        let function = call(|out| unsafe { napi_get_reference_value(env, self.raw, out) });
        let this = call(|out| unsafe { napi_get_undefined(env, out) });
        let result = checked(self.env, |out| unsafe {
            napi_call_function(env, this, function, N, raw.as_ptr(), out)
        })?;
        Ok(unsafe { JsValue::from_napi_value(result as usize, self.env) })
    }
}

impl Drop for NodeFunction {
    fn drop(&mut self) {
        unsafe { napi_delete_reference(self.env.into_raw() as napi_env, self.raw) };
    }
}

pub(crate) struct HandleScope {
    pub(crate) env: napi_env,
    pub(crate) raw: napi_handle_scope,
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

pub(crate) fn checked<T: Default>(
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

pub(crate) fn call<T: Default>(operation: impl FnOnce(*mut T) -> napi_status) -> T {
    let mut output = T::default();
    let status = operation(&mut output);

    if status != Status::napi_ok {
        panic!("Node-API operation failed with status {status}");
    }

    output
}
