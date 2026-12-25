use super::TransportError;
use crate::node::{call, checked};
use crate::{JsBuffer, JsBufferKind, JsEnv, JsHandleError, JsValue, JsValueType};
pub use napi_sys;
use napi_sys::{napi_call_function, napi_env, napi_get_undefined, napi_value};
use std::ptr;

/// Creates an empty JavaScript array in `js`.
///
/// # Panics
///
/// Panics if Node-API cannot create or retain the array.
pub fn empty_array(js: JsEnv) -> JsValue {
    let _scope = HandleScope::open(js);
    let array = call(|out| unsafe { napi_sys::napi_create_array(js.into_raw() as napi_env, out) });
    unsafe { JsValue::retain_object(js, array) }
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
    JsBuffer::new(env, kind, len)?.into_js_handle(env)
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
    value.with_value(|_, view| unsafe { JsBuffer::release_registered(value.env(), view) })
}

/// Detaches a Rustier buffer given a local handle rather than an owned value.
///
/// # Errors
///
/// Returns an error if Node.js cannot detach the backing store.
///
/// # Safety
///
/// `view` must be a live local handle in `env`. The same storage and
/// aliasing restrictions as [`free_buffer`] apply.
pub unsafe fn free_local_buffer(env: JsEnv, view: napi_value) -> Result<(), JsHandleError> {
    unsafe { JsBuffer::release_registered(env, view) }
}

pub use crate::node::{HandleScope, LocalValue};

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
pub struct NodeFunction(JsValue);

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
        if value.type_of() != JsValueType::Function {
            return Err(TransportError::Static(
                "Expected a JavaScript function import",
            ));
        }
        Ok(Self(value))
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
        let scope = HandleScope::open(self.0.env());
        let mut raw = [ptr::null_mut(); N];
        for (slot, arg) in raw.iter_mut().zip(args) {
            *slot = scope.value(arg)?;
        }
        Ok(unsafe { self.call_scoped(&scope, &raw) }?.own())
    }

    /// Calls the function with local arguments and discards the result.
    ///
    /// # Errors
    ///
    /// Returns an error if the function throws or Node-API rejects the call.
    ///
    /// # Safety
    ///
    /// All arguments must be live local handles in this function's environment.
    pub unsafe fn discard_local(&self, args: &[napi_value]) -> Result<(), JsHandleError> {
        unsafe { self.invoke(args, ptr::null_mut()) }
    }

    /// Calls the function and returns a value borrowed from `scope`.
    ///
    /// # Errors
    ///
    /// Returns an error if the function throws or Node-API rejects the call.
    ///
    /// # Safety
    ///
    /// `scope` must be the current scope in this function's environment.
    /// All arguments must be live local handles in that environment.
    pub unsafe fn call_scoped<'a>(
        &self,
        scope: &'a HandleScope,
        args: &[napi_value],
    ) -> Result<LocalValue<'a>, JsHandleError> {
        let mut raw = ptr::null_mut();
        unsafe { self.invoke(args, &mut raw) }?;
        Ok(LocalValue {
            scope: &scope.env,
            raw,
        })
    }

    #[inline]
    unsafe fn invoke(
        &self,
        args: &[napi_value],
        result: *mut napi_value,
    ) -> Result<(), JsHandleError> {
        let env = self.0.env().into_raw() as napi_env;
        let this = call(|out| unsafe { napi_get_undefined(env, out) });
        let function = self.0.value(env);
        checked(self.0.env(), |_: *mut ()| unsafe {
            napi_call_function(env, this, function, args.len(), args.as_ptr(), result)
        })
        .map_err(Into::into)
    }
}
