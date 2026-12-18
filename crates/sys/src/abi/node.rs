use super::TransportError;
use crate::node::{call, checked};
use crate::{JsBuffer, JsBufferKind, JsEnv, JsHandleError, JsValue};
pub use napi_sys;
use napi_sys::{
    ValueType, napi_call_function, napi_create_reference, napi_delete_reference, napi_env,
    napi_get_reference_value, napi_get_undefined, napi_ref, napi_status, napi_typeof, napi_value,
};
use std::{ffi::c_void, ptr};

/// Creates an environment handle for a Node-API callback.
///
/// # Safety
///
/// `env` must be live and owned by the current thread. `data` must be
/// null or a pointer returned by [`allocate_static_data`] for `env`.
/// Neither the handle nor values derived from it may be used once
/// cleanup of `env` begins.
pub unsafe fn env_from_raw(env: napi_env, data: *mut c_void) -> JsEnv {
    unsafe { JsEnv::from_raw(env, data) }
}

/// Registers `state` as callback data to be dropped when `env` is cleaned up.
///
/// Pass the returned pointer to [`env_from_raw`]. The cleanup hook owns
/// the pointer; the caller must not free it.
///
/// # Errors
///
/// Returns the Node-API status code and drops `state` if registration fails.
///
/// # Safety
///
/// `env` must be a live Node-API environment on the current thread.
/// Cleanup must not have started.
pub unsafe fn allocate_static_data<T: 'static>(
    env: napi_env,
    state: T,
) -> Result<*mut c_void, napi_status> {
    unsafe { JsEnv::allocate_static_data(env, state) }
}

/// Borrows the callback data associated with `env`.
///
/// Returns `None` if no data was supplied or the stored type is not `T`.
///
/// # Safety
///
/// The caller must be on the environment's owning thread. The borrow
/// must end before cleanup of the environment begins.
pub unsafe fn static_data<T: 'static>(env: &JsEnv) -> Option<&T> {
    unsafe { env.static_data() }
}

/// Throws a JavaScript exception named `RustError` in `env`.
///
/// # Panics
///
/// Panics if Node-API cannot create, name or throw the exception.
pub fn throw_error(env: JsEnv, error: TransportError) {
    env.throw_error(error);
}

/// Consumes `value` and returns a local handle in the current Node-API scope.
///
/// # Safety
///
/// A handle scope for `value`'s environment must be open on the owning
/// thread. Use the result only in that environment and before the scope
/// closes.
pub unsafe fn into_napi_value(value: JsValue) -> napi_sys::napi_value {
    unsafe { value.into_napi_value() as napi_sys::napi_value }
}

/// Creates a Rustier typed array containing `len` zeroed elements.
///
/// `kind` is the discriminant of a [`JsBufferKind`]. The length is in
/// elements, not bytes.
///
/// # Errors
///
/// Returns an error if `kind` is unknown, the size is too large or the
/// runtime cannot create the array.
pub fn allocate_buffer(env: JsEnv, kind: u32, len: usize) -> Result<JsValue, JsHandleError> {
    let kind = JsBufferKind::from_raw(kind).ok_or(JsHandleError::Message("invalid buffer kind"))?;
    JsBuffer::new(env, kind, len)?.as_js_handle(env)
}

/// Detaches the backing store of a Rustier typed array.
///
/// Does nothing if `value` is not a live Rustier buffer.
///
/// # Errors
///
/// Returns an error if Node.js fails to detach the backing store.
///
/// # Safety
///
/// All borrows of the storage must have ended. Neither Rust nor
/// JavaScript may use any pointer or view to access the storage again.
pub unsafe fn free_buffer(value: JsValue) -> Result<(), JsHandleError> {
    if let Some(buffer) = JsBuffer::from_js_handle(value) {
        unsafe { buffer.free()? };
    }
    Ok(())
}

#[doc(hidden)]
pub use crate::node::HandleScope;

/// A JavaScript function retained across Node-API callbacks.
///
/// The function can be called repeatedly in its original environment.
/// Dropping the handle releases the strong reference.
///
/// # Examples
///
/// ```
/// use rustier_sys::{JsValue, abi::NodeFunction};
///
/// fn call_twice(function: JsValue) {
///     let f = NodeFunction::bind(function).unwrap();
///     f.call([]).unwrap();
///     f.call([]).unwrap();
/// }
/// ```
pub struct NodeFunction {
    raw: napi_ref,
    env: JsEnv,
}

impl NodeFunction {
    /// Creates a strong reference to `value`.
    ///
    /// # Errors
    ///
    /// Returns an error if `value` is not a function.
    ///
    /// # Panics
    ///
    /// Panics if Node-API cannot inspect or retain the function.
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

    /// Calls the function with `undefined` as the receiver and `args` as
    /// its positional arguments.
    ///
    /// The returned handle remains valid after the call's local scope closes.
    ///
    /// # Errors
    ///
    /// Returns an error if an argument belongs to another environment,
    /// the function throws, or Node-API rejects the call.
    pub fn call<const N: usize>(&self, args: [&JsValue; N]) -> Result<JsValue, JsHandleError> {
        let scope = HandleScope::open(self.env);
        let mut raw = [ptr::null_mut(); N];
        for (slot, arg) in raw.iter_mut().zip(args) {
            *slot = scope.value(arg)?;
        }
        unsafe { self.call_local(&raw) }
    }

    #[doc(hidden)]
    pub fn call_buffer(&self, bytes: &[u8]) -> Result<JsValue, JsHandleError> {
        let scope = HandleScope::open(self.env);
        unsafe { self.call_local(&[scope.buffer(bytes)?]) }
    }

    #[doc(hidden)]
    /// # Safety
    /// All arguments must be live local handles in this function's environment.
    pub unsafe fn call_local(&self, args: &[napi_value]) -> Result<JsValue, JsHandleError> {
        let env = self.env.into_raw() as napi_env;
        let this = call(|out| unsafe { napi_get_undefined(env, out) });
        let function = call(|out| unsafe { napi_get_reference_value(env, self.raw, out) });
        let result = checked(self.env, |out| unsafe {
            napi_call_function(env, this, function, args.len(), args.as_ptr(), out)
        })?;
        Ok(unsafe { JsValue::from_napi_value(result as usize, self.env) })
    }
}

impl Drop for NodeFunction {
    fn drop(&mut self) {
        unsafe { napi_delete_reference(self.env.into_raw() as napi_env, self.raw) };
    }
}
