//! Low-level handles for Node.js environments and values.

use std::{
    any::TypeId,
    cmp::Ordering,
    ffi::c_void,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ptr,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

use crate::{
    JsValueType,
    abi::TransportError,
    node::{HandleScope, LocalValue, call, checked, try_call},
};
use napi_sys::{
    Status, ValueType, napi_create_object, napi_create_reference, napi_create_string_utf8,
    napi_create_type_error, napi_delete_reference, napi_env, napi_get_named_property,
    napi_get_reference_value, napi_get_value_bool, napi_get_value_double,
    napi_get_value_string_utf8, napi_get_value_string_utf16, napi_ref, napi_reference_ref,
    napi_reference_unref, napi_status, napi_typeof, napi_value,
};

/// A borrowed Node-API environment and its optional callback data.
///
/// Two handles compare equal if they refer to the same `napi_env`, even
/// when their callback data differs. Copying a handle does not extend the
/// lifetime of the environment or the data.
#[derive(Debug, Clone, Copy)]
pub struct JsEnv(usize, *mut c_void, PhantomData<Rc<()>>);

impl PartialEq for JsEnv {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for JsEnv {}
impl PartialOrd for JsEnv {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for JsEnv {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}
impl Hash for JsEnv {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[repr(C)]
struct CallbackData<T> {
    kind: TypeId,
    state: T,
}

impl JsEnv {
    /// Stores `state` until Node.js cleans up `env`.
    ///
    /// The returned pointer can be passed as callback data to
    /// [`from_raw`](Self::from_raw). The cleanup hook owns the allocation;
    /// the caller must not free it.
    ///
    /// # Errors
    ///
    /// If registering the cleanup hook fails, drops `state` and returns
    /// the Node-API status code.
    ///
    /// # Safety
    ///
    /// `env` must be a live Node-API environment on the current thread.
    /// Cleanup must not have started.
    pub unsafe fn allocate_static_data<T: 'static>(
        env: napi_env,
        state: T,
    ) -> Result<*mut c_void, napi_status> {
        unsafe extern "C" fn cleanup<T>(data: *mut c_void) {
            drop(unsafe { Box::from_raw(data.cast::<CallbackData<T>>()) });
        }

        let data = Box::into_raw(Box::new(CallbackData {
            kind: TypeId::of::<T>(),
            state,
        }))
        .cast();
        let status = unsafe { napi_sys::napi_add_env_cleanup_hook(env, Some(cleanup::<T>), data) };
        if status != Status::napi_ok {
            unsafe { cleanup::<T>(data) };
            return Err(status);
        }
        Ok(data)
    }

    /// Returns a reference to the callback data, or `None` if no data was
    /// supplied or the stored value is not of type `T`.
    ///
    /// # Safety
    ///
    /// Both this call and all uses of the returned reference must precede
    /// cleanup of the environment.
    pub unsafe fn static_data<T: 'static>(&self) -> Option<&T> {
        let kind = unsafe { self.1.cast::<TypeId>().as_ref()? };
        (*kind == TypeId::of::<T>()).then(|| unsafe { &(*self.1.cast::<CallbackData<T>>()).state })
    }

    /// Creates an environment handle from a Node-API callback's arguments.
    ///
    /// # Safety
    ///
    /// `raw` must be a live `napi_env` on its owning thread. `data` must be
    /// null or the pointer returned by [`Self::allocate_static_data`] for
    /// that environment. Neither the handle nor values derived from it may
    /// be used after environment cleanup begins.
    pub unsafe fn from_raw(raw: napi_env, data: *mut c_void) -> Self {
        Self(raw as usize, data, PhantomData)
    }

    /// Returns the address of the underlying `napi_env`.
    ///
    /// This does not transfer ownership or include the callback data.
    pub fn into_raw(self) -> usize {
        self.0
    }

    /// Throws a JavaScript `Error` with the name `RustError` and the
    /// supplied message.
    ///
    /// # Panics
    ///
    /// Panics if Node-API cannot create, name or throw the exception.
    pub fn throw_error(&self, error: TransportError) {
        let env = self.into_raw() as napi_env;
        let message = error.as_ref();
        let message = call(|output| unsafe {
            napi_create_string_utf8(env, message.as_ptr().cast(), message.len() as isize, output)
        });
        let exception = call(|output| unsafe {
            napi_sys::napi_create_error(env, ptr::null_mut(), message, output)
        });
        let name = call(|output| unsafe {
            napi_create_string_utf8(env, c"RustError".as_ptr(), 9, output)
        });
        let status =
            unsafe { napi_sys::napi_set_named_property(env, exception, c"name".as_ptr(), name) };

        if status != Status::napi_ok {
            panic!("Could not name RustError");
        }

        let status = unsafe { napi_sys::napi_throw(env, exception) };

        if status != Status::napi_ok {
            panic!("Could not throw RustError");
        }
    }
}

/// A strong reference to a JavaScript value in a Node-API environment.
///
/// Clones refer to the same value. Dropping the last handle releases the
/// reference. Use [`with_value`](Self::with_value) to obtain a local
/// `napi_value` for a Node-API call.
pub struct JsValue {
    raw: napi_ref,
    env: JsEnv,
    wrapped: bool,
    shared: AtomicBool,
}

impl std::fmt::Debug for JsValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsValue")
            .field("raw", &self.raw)
            .field("env", &self.env)
            .field("wrapped", &self.wrapped)
            .finish()
    }
}

impl JsValue {
    /// Creates a JavaScript number from `value`.
    pub fn number(js: JsEnv, value: f64) -> Self {
        Self::new(js, |scope| scope.number(value))
    }

    /// Creates a bigint from a signed 64-bit integer.
    pub fn i64(js: JsEnv, value: i64) -> Self {
        Self::new(js, |scope| scope.i64(value))
    }

    /// Creates a bigint from an unsigned 64-bit integer.
    pub fn u64(js: JsEnv, value: u64) -> Self {
        Self::new(js, |scope| scope.u64(value))
    }

    /// Creates a bigint from a signed 128-bit integer.
    pub fn i128(js: JsEnv, value: i128) -> Self {
        Self::new(js, |scope| scope.i128(value))
    }

    /// Creates a bigint from an unsigned 128-bit integer.
    pub fn u128(js: JsEnv, value: u128) -> Self {
        Self::new(js, |scope| scope.u128(value))
    }

    /// Copies `value` into a JavaScript string.
    pub fn string(js: JsEnv, value: &str) -> Self {
        Self::new(js, |scope| scope.string(value))
    }

    /// Returns the JavaScript boolean corresponding to `value`.
    pub fn boolean(js: JsEnv, value: bool) -> Self {
        Self::new(js, |scope| scope.boolean(value))
    }

    /// Creates a fresh symbol, optionally giving it a description.
    pub fn symbol(js: JsEnv, description: Option<&str>) -> Self {
        Self::new(js, |scope| {
            let description = description.map_or(ptr::null_mut(), |text| scope.string(text));
            call(|out| unsafe {
                napi_sys::napi_create_symbol(js.into_raw() as napi_env, description, out)
            })
        })
    }

    /// Returns the JavaScript value `null`.
    pub fn null(js: JsEnv) -> Self {
        Self::new(js, |_| {
            call(|out| unsafe { napi_sys::napi_get_null(js.into_raw() as napi_env, out) })
        })
    }

    /// Returns the JavaScript value `undefined`.
    pub fn undefined(js: JsEnv) -> Self {
        Self::new(js, HandleScope::undefined)
    }

    /// Creates a new JavaScript object with no own properties.
    pub fn object(js: JsEnv) -> Self {
        Self::new(js, |_| {
            call(|out| unsafe { napi_create_object(js.into_raw() as napi_env, out) })
        })
    }

    pub(crate) fn type_error(js: JsEnv, message: &str) -> Self {
        Self::new(js, |scope| {
            let message = scope.string(message);
            call(|out| unsafe {
                napi_create_type_error(js.into_raw() as napi_env, ptr::null_mut(), message, out)
            })
        })
    }

    fn new(js: JsEnv, create: impl FnOnce(&HandleScope) -> napi_value) -> Self {
        HandleScope::with(js, |scope| {
            let raw = create(scope);
            LocalValue {
                scope: &scope.env,
                raw,
            }
            .own()
        })
    }

    fn wrap(env: napi_env, value: napi_value) -> napi_value {
        // Node-API references cannot hold primitives. A private wrapper keeps any
        // JavaScript value alive without changing its identity or representation.
        let wrapper = call(|output| unsafe { napi_create_object(env, output) });
        let property = napi_sys::napi_property_descriptor {
            utf8name: c"value".as_ptr(),
            name: ptr::null_mut(),
            method: None,
            getter: None,
            setter: None,
            value,
            attributes: napi_sys::PropertyAttributes::default,
            data: ptr::null_mut(),
        };
        // Define an own data property rather than invoking a possible inherited
        // setter on Object.prototype.
        let status = unsafe { napi_sys::napi_define_properties(env, wrapper, 1, &property) };
        if status != Status::napi_ok {
            panic!("Could not define the JavaScript value wrapper: Node-API status {status}");
        }
        wrapper
    }

    /// Returns the environment that owns this value.
    pub fn env(&self) -> JsEnv {
        self.env
    }

    /// Opens a handle scope and calls `read` with the environment and
    /// a local handle to this value.
    ///
    /// The scope closes when `read` returns. The local handle must not
    /// be used afterward, even if `self` is still alive.
    pub fn with_value<T>(&self, read: impl FnOnce(napi_env, napi_value) -> T) -> T {
        self.with_local(|value| read(value.napi_env(), value.raw))
    }

    pub fn with_local<T>(&self, read: impl FnOnce(LocalValue<'_>) -> T) -> T {
        HandleScope::with(self.env, |scope| {
            read(LocalValue {
                scope: &scope.env,
                raw: self.value(self.env.into_raw() as napi_env),
            })
        })
    }

    #[inline]
    pub(crate) fn value(&self, env: napi_env) -> napi_value {
        let value = call(|output| unsafe { napi_get_reference_value(env, self.raw, output) });
        if self.wrapped {
            call(|output| unsafe { napi_get_named_property(env, value, c"value".as_ptr(), output) })
        } else {
            value
        }
    }

    /// Returns the type of the value without converting it.
    pub fn type_of(&self) -> JsValueType {
        self.with_local(|value| value.type_of())
    }
}

impl LocalValue<'_> {
    pub fn type_of(self) -> JsValueType {
        match call(|output| unsafe { napi_typeof(self.napi_env(), self.raw, output) }) {
            ValueType::napi_string => JsValueType::String,
            ValueType::napi_number => JsValueType::Number,
            ValueType::napi_bigint => JsValueType::Bigint,
            ValueType::napi_boolean => JsValueType::Boolean,
            ValueType::napi_symbol => JsValueType::Symbol,
            ValueType::napi_undefined => JsValueType::Undefined,
            ValueType::napi_null => JsValueType::Null,
            ValueType::napi_object | ValueType::napi_external => JsValueType::Object,
            ValueType::napi_function => JsValueType::Function,
            _ => unreachable!("unexpected Node-API value type"),
        }
    }
}

impl JsValue {
    /// Returns the number as an `f64`, or `None` for other types.
    pub fn as_f64(&self) -> Option<f64> {
        self.with_local(|value| value.as_f64())
    }

    /// Returns the bigint as an `i64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_i64(&self) -> Option<i64> {
        self.with_local(|value| value.as_i64())
    }

    /// Returns the bigint as a `u64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_u64(&self) -> Option<u64> {
        self.with_local(|value| value.as_u64())
    }

    pub(super) fn bigint_parts(&self) -> Option<(bool, u128)> {
        self.with_local(|value| value.bigint_parts())
    }

    /// Returns the boolean, or `None` for other types.
    pub fn as_bool(&self) -> Option<bool> {
        self.with_local(|value| value.as_bool())
    }

    /// Copies the string into a new [`String`], or returns `None` for
    /// other types. Unpaired surrogates become U+FFFD.
    pub fn to_string(&self) -> Option<String> {
        self.with_local(|value| value.to_string())
    }

    /// Reads the `message` property of an exception.
    ///
    /// Returns `None` if the property is absent, is not a string or
    /// throws an exception when read.
    pub fn exception_message(&self) -> Option<String> {
        if !matches!(self.type_of(), JsValueType::Object | JsValueType::Function) {
            return None;
        }
        self.with_local(|thrown| {
            let raw = checked(self.env, |output| unsafe {
                napi_get_named_property(thrown.napi_env(), thrown.raw, c"message".as_ptr(), output)
            })
            .ok()?;
            LocalValue { raw, ..thrown }.to_string()
        })
    }

    /// Creates a strong reference to a local Node-API value.
    ///
    /// # Safety
    ///
    /// `value` must be a valid `napi_value` in an open handle scope of
    /// `env`. The caller must be on the owning thread and able to call
    /// Node-API. The resulting reference must not outlive `env`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rustier_sys::JsValue;
    ///
    /// fn retain(value: &JsValue) -> JsValue {
    ///     value.with_value(|_, raw| {
    ///         // SAFETY: The local handle is in scope and belongs to this value's environment.
    ///         unsafe { JsValue::from_napi_value(raw, value.env()) }
    ///     })
    /// }
    /// ```
    pub unsafe fn from_napi_value(value: napi_value, env: JsEnv) -> Self {
        let kind = call(|out| unsafe { napi_typeof(env.into_raw() as napi_env, value, out) });
        if matches!(kind, ValueType::napi_object | ValueType::napi_function) {
            return unsafe { Self::retain_object(env, value) };
        }
        HandleScope::with(env, |_| {
            let wrapper = Self::wrap(env.into_raw() as napi_env, value);
            let mut owned = unsafe { Self::retain_object(env, wrapper) };
            owned.wrapped = true;
            owned
        })
    }

    pub(crate) unsafe fn retain_object(env: JsEnv, value: napi_value) -> Self {
        let native = env.into_raw() as napi_env;
        let raw = call(|out| unsafe { napi_create_reference(native, value, 1, out) });
        Self {
            raw,
            env,
            wrapped: false,
            shared: AtomicBool::new(false),
        }
    }

    /// Consumes the strong reference and returns a local `napi_value`.
    ///
    /// # Safety
    ///
    /// The owning thread must have an open handle scope for this value's
    /// environment. Use the result only in that environment and before
    /// the scope closes.
    pub unsafe fn into_napi_value(self) -> napi_value {
        self.value(self.env.into_raw() as napi_env)
    }
}

impl LocalValue<'_> {
    /// Returns the array length if Node-API recognizes this value as an array.
    pub fn array_length(self) -> Option<u32> {
        try_call(|out| unsafe { napi_sys::napi_get_array_length(self.napi_env(), self.raw, out) })
            .ok()
    }

    /// Calls `read` with the indexed property at `index`. Returns an
    /// error if property access fails, including when a getter throws.
    pub fn with_element<T>(
        self,
        index: u32,
        read: impl FnOnce(LocalValue<'_>) -> T,
    ) -> Result<T, crate::JsHandleError> {
        let raw = checked(*self.scope, |out| unsafe {
            napi_sys::napi_get_element(self.napi_env(), self.raw, index, out)
        })?;
        Ok(read(LocalValue { raw, ..self }))
    }

    /// Retains the value beyond the current scope.
    pub fn own(self) -> JsValue {
        unsafe { JsValue::from_napi_value(self.raw, *self.scope) }
    }

    /// Returns the number, or `None` for other types.
    #[inline]
    pub fn as_f64(self) -> Option<f64> {
        try_call(|out| unsafe { napi_get_value_double(self.napi_env(), self.raw, out) }).ok()
    }

    /// Returns the boolean, or `None` for other types.
    #[inline]
    pub fn as_bool(self) -> Option<bool> {
        try_call(|out| unsafe { napi_get_value_bool(self.napi_env(), self.raw, out) }).ok()
    }

    /// Returns the bigint if it fits in an `i64`.
    #[inline]
    pub fn as_i64(self) -> Option<i64> {
        let mut lossless = false;
        let value = try_call(|out| unsafe {
            napi_sys::napi_get_value_bigint_int64(self.napi_env(), self.raw, out, &mut lossless)
        })
        .ok()?;
        lossless.then_some(value)
    }

    /// Returns the bigint if it fits in a `u64`.
    #[inline]
    pub fn as_u64(self) -> Option<u64> {
        let mut lossless = false;
        let value = try_call(|out| unsafe {
            napi_sys::napi_get_value_bigint_uint64(self.napi_env(), self.raw, out, &mut lossless)
        })
        .ok()?;
        lossless.then_some(value)
    }

    fn bigint_parts(self) -> Option<(bool, u128)> {
        let mut words = [0u64; 2];
        let mut count = words.len();
        let mut sign = 0;
        let status = unsafe {
            napi_sys::napi_get_value_bigint_words(
                self.napi_env(),
                self.raw,
                &mut sign,
                &mut count,
                words.as_mut_ptr(),
            )
        };
        (status == Status::napi_ok && count <= words.len()).then(|| {
            (
                sign != 0,
                (u128::from(words[1]) << 64) | u128::from(words[0]),
            )
        })
    }

    /// Returns the bigint if it fits in an `i128`.
    pub fn as_i128(self) -> Option<i128> {
        super::signed_bigint(self.bigint_parts()?)
    }

    /// Returns the bigint if it fits in a `u128`.
    pub fn as_u128(self) -> Option<u128> {
        let (negative, magnitude) = self.bigint_parts()?;
        (!negative).then_some(magnitude)
    }

    /// Copies a string into Rust, or returns `None` for other types.
    pub fn to_string(self) -> Option<String> {
        // A truncated write can leave up to three bytes before the trailing NUL.
        let mut local = [0u8; 132];
        let written = try_call(|out| unsafe {
            napi_get_value_string_utf8(
                self.napi_env(),
                self.raw,
                local.as_mut_ptr().cast(),
                local.len(),
                out,
            )
        })
        .ok()?;
        if written + 4 < local.len() {
            let mut bytes = Vec::with_capacity(written + 1);
            bytes.extend_from_slice(&local[..written]);
            // Node-API wrote a complete UTF-8 string.
            return Some(unsafe { String::from_utf8_unchecked(bytes) });
        }

        let units = call(|out| unsafe {
            napi_get_value_string_utf16(self.napi_env(), self.raw, ptr::null_mut(), 0, out)
        });
        let mut bytes = Vec::<u8>::new();
        // Avoid scanning the string for its UTF-8 length when the worst-case
        // size fits. Keep the exact-size path for large or constrained inputs.
        if units > 64 * 1024 || bytes.try_reserve_exact(units * 3 + 1).is_err() {
            let length = call(|out| unsafe {
                napi_get_value_string_utf8(self.napi_env(), self.raw, ptr::null_mut(), 0, out)
            });
            bytes.reserve_exact(length + 1);
        }
        let written = call(|output| unsafe {
            napi_get_value_string_utf8(
                self.napi_env(),
                self.raw,
                bytes.as_mut_ptr().cast(),
                bytes.capacity(),
                output,
            )
        });
        // Node-API wrote `written` valid UTF-8 bytes followed by a terminator.
        unsafe {
            bytes.set_len(written);
        }
        bytes.shrink_to(written + 1);
        Some(unsafe { String::from_utf8_unchecked(bytes) })
    }
}

impl Clone for JsValue {
    fn clone(&self) -> Self {
        let env = self.env.into_raw() as napi_env;
        let _: u32 = call(|output| unsafe { napi_reference_ref(env, self.raw, output) });
        self.shared.store(true, Relaxed);
        Self {
            raw: self.raw,
            env: self.env,
            wrapped: self.wrapped,
            shared: AtomicBool::new(true),
        }
    }
}

impl Drop for JsValue {
    fn drop(&mut self) {
        let env = self.env.into_raw() as napi_env;
        // A never-cloned reference can be deleted while strong, without
        // transitioning it to a weak reference first.
        if *self.shared.get_mut() {
            let mut count = 0;
            let status = unsafe { napi_reference_unref(env, self.raw, &mut count) };
            if status != Status::napi_ok || count != 0 {
                return;
            }
        }
        unsafe { napi_delete_reference(env, self.raw) };
    }
}
