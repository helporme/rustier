//! Low-level handles for Node.js environments and values.

use std::{
    any::TypeId,
    cmp::Ordering,
    ffi::c_void,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ptr,
    rc::Rc,
};

use crate::{
    JsValueType,
    abi::TransportError,
    node::{HandleScope, call, checked},
};
use napi_sys::{
    Status, ValueType, napi_create_double, napi_create_object, napi_create_reference,
    napi_create_string_utf8, napi_create_type_error, napi_delete_reference, napi_env,
    napi_get_boolean, napi_get_named_property, napi_get_reference_value, napi_get_undefined,
    napi_get_value_bool, napi_get_value_double, napi_get_value_string_utf8, napi_ref,
    napi_reference_ref, napi_reference_unref, napi_status, napi_typeof, napi_value, napi_valuetype,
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
#[derive(Debug)]
pub struct JsValue {
    raw: napi_ref,
    env: JsEnv,
    _marker: PhantomData<Rc<()>>,
}

impl JsValue {
    /// Creates a JavaScript number from `value`.
    pub fn number(js: JsEnv, value: f64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_create_double(env, value, output)
        })
    }

    /// Creates a bigint from a signed 64-bit integer.
    pub fn i64(js: JsEnv, value: i64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_create_bigint_int64(env, value, output)
        })
    }

    /// Creates a bigint from an unsigned 64-bit integer.
    pub fn u64(js: JsEnv, value: u64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_create_bigint_uint64(env, value, output)
        })
    }

    /// Creates a bigint from a signed 128-bit integer.
    pub fn i128(js: JsEnv, value: i128) -> Self {
        Self::bigint_from_words(js, value.is_negative(), value.unsigned_abs())
    }

    /// Creates a bigint from an unsigned 128-bit integer.
    pub fn u128(js: JsEnv, value: u128) -> Self {
        Self::bigint_from_words(js, false, value)
    }

    fn bigint_from_words(js: JsEnv, negative: bool, magnitude: u128) -> Self {
        let words = [magnitude as u64, (magnitude >> 64) as u64];
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_create_bigint_words(
                env,
                negative.into(),
                words.len(),
                words.as_ptr(),
                output,
            )
        })
    }

    /// Copies `value` into a JavaScript string.
    pub fn string(js: JsEnv, value: &str) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_create_string_utf8(env, value.as_ptr().cast(), value.len() as isize, output)
        })
    }

    /// Returns the JavaScript boolean corresponding to `value`.
    pub fn boolean(js: JsEnv, value: bool) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_get_boolean(env, value, output)
        })
    }

    /// Creates a fresh symbol, optionally giving it a description.
    pub fn symbol(js: JsEnv, description: Option<&str>) -> Self {
        Self::new(js, |env, output| {
            let description = description.map_or(ptr::null_mut(), |text| {
                call(|result| unsafe {
                    napi_create_string_utf8(env, text.as_ptr().cast(), text.len() as isize, result)
                })
            });
            unsafe { napi_sys::napi_create_symbol(env, description, output) }
        })
    }

    /// Returns the JavaScript value `null`.
    pub fn null(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_get_null(env, output)
        })
    }

    /// Returns the JavaScript value `undefined`.
    pub fn undefined(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe { napi_get_undefined(env, output) })
    }

    /// Creates a new JavaScript object with no own properties.
    pub fn object(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe { napi_create_object(env, output) })
    }

    pub(crate) fn type_error(js: JsEnv, message: &str) -> Self {
        Self::new(js, |env, output| {
            let message = call(|result| unsafe {
                napi_create_string_utf8(
                    env,
                    message.as_ptr().cast(),
                    message.len() as isize,
                    result,
                )
            });

            unsafe { napi_create_type_error(env, ptr::null_mut(), message, output) }
        })
    }

    fn new(js: JsEnv, create: impl FnOnce(napi_env, *mut napi_value) -> napi_status) -> Self {
        let env = js.into_raw() as napi_env;
        let _scope = HandleScope::open(js);
        let value = call(|output| create(env, output));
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
        let reference = call(|output| unsafe { napi_create_reference(env, wrapper, 1, output) });

        Self {
            raw: reference,
            env: js,
            _marker: PhantomData,
        }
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
        let env = self.env.into_raw() as napi_env;
        let _scope = HandleScope::open(self.env);
        let value = self.value(env);

        read(env, value)
    }

    pub(crate) fn value(&self, env: napi_env) -> napi_value {
        let wrapper = call(|output| unsafe { napi_get_reference_value(env, self.raw, output) });
        call(|output| unsafe { napi_get_named_property(env, wrapper, c"value".as_ptr(), output) })
    }

    fn read<T>(
        &self,
        expected: napi_valuetype,
        read: impl FnOnce(napi_env, napi_value) -> T,
    ) -> Option<T> {
        self.with_value(|env, value| {
            let actual = call(|output| unsafe { napi_typeof(env, value, output) });

            if actual != expected {
                return None;
            }

            Some(read(env, value))
        })
    }

    /// Returns the type of the value without converting it.
    pub fn type_of(&self) -> JsValueType {
        self.with_value(|env, value| {
            match call(|output| unsafe { napi_typeof(env, value, output) }) {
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
        })
    }

    /// Returns the number as an `f64`, or `None` for other types.
    pub fn as_f64(&self) -> Option<f64> {
        self.read(ValueType::napi_number, |env, value| {
            call(|output| unsafe { napi_get_value_double(env, value, output) })
        })
    }

    /// Returns the bigint as an `i64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_i64(&self) -> Option<i64> {
        self.with_value(|env, value| {
            let mut result = 0;
            let mut lossless = false;
            let status = unsafe {
                napi_sys::napi_get_value_bigint_int64(env, value, &mut result, &mut lossless)
            };
            (status == Status::napi_ok && lossless).then_some(result)
        })
    }

    /// Returns the bigint as a `u64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_u64(&self) -> Option<u64> {
        self.with_value(|env, value| {
            let mut result = 0;
            let mut lossless = false;
            let status = unsafe {
                napi_sys::napi_get_value_bigint_uint64(env, value, &mut result, &mut lossless)
            };
            (status == Status::napi_ok && lossless).then_some(result)
        })
    }

    pub(super) fn bigint_parts(&self) -> Option<(bool, u128)> {
        self.read(ValueType::napi_bigint, |env, value| {
            let mut words = [0u64; 2];
            let mut count = words.len();
            let sign: i32 = call(|sign| unsafe {
                napi_sys::napi_get_value_bigint_words(
                    env,
                    value,
                    sign,
                    &mut count,
                    words.as_mut_ptr(),
                )
            });
            (count <= words.len()).then(|| {
                (
                    sign != 0,
                    (u128::from(words[1]) << 64) | u128::from(words[0]),
                )
            })
        })?
    }

    /// Returns the boolean, or `None` for other types.
    pub fn as_bool(&self) -> Option<bool> {
        self.read(ValueType::napi_boolean, |env, value| {
            call(|output| unsafe { napi_get_value_bool(env, value, output) })
        })
    }

    /// Copies the string into a new [`String`], or returns `None` for
    /// other types. Unpaired surrogates become U+FFFD.
    pub fn to_string(&self) -> Option<String> {
        self.read(ValueType::napi_string, |env, value| {
            let length: usize = call(|output| unsafe {
                napi_get_value_string_utf8(env, value, ptr::null_mut(), 0, output)
            });
            let capacity = length
                .checked_add(1)
                .expect("JavaScript string is too long");
            let mut bytes = vec![0; capacity];
            let written = call(|output| unsafe {
                napi_get_value_string_utf8(
                    env,
                    value,
                    bytes.as_mut_ptr().cast(),
                    bytes.len(),
                    output,
                )
            });

            bytes.truncate(written);

            String::from_utf8(bytes).expect("Node-API returned invalid UTF-8")
        })
    }

    /// Reads the `message` property of an exception.
    ///
    /// Returns `None` if the property is absent, is not a string or
    /// throws an exception when read.
    pub fn exception_message(&self) -> Option<String> {
        if !matches!(self.type_of(), JsValueType::Object | JsValueType::Function) {
            return None;
        }
        self.with_value(|env, thrown| {
            let message = checked(self.env, |output| unsafe {
                napi_get_named_property(env, thrown, c"message".as_ptr(), output)
            })
            .ok()?;
            unsafe { Self::from_napi_value(message as usize, self.env) }.to_string()
        })
    }

    /// Creates a strong reference to a local Node-API value.
    ///
    /// # Safety
    ///
    /// `raw` must be a valid `napi_value` in an open handle scope of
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
    ///         unsafe { JsValue::from_napi_value(raw as usize, value.env()) }
    ///     })
    /// }
    /// ```
    pub unsafe fn from_napi_value(raw: usize, env: JsEnv) -> Self {
        Self::new(env, |_, output| {
            unsafe {
                *output = raw as napi_value;
            }

            Status::napi_ok
        })
    }

    /// Consumes the strong reference and returns a local `napi_value`
    /// as an address.
    ///
    /// # Safety
    ///
    /// The owning thread must have an open handle scope for this value's
    /// environment. Use the result only in that environment and before
    /// the scope closes.
    pub unsafe fn into_napi_value(self) -> usize {
        let env = self.env.into_raw() as napi_env;
        let value = self.value(env);

        value as usize
    }
}

impl Clone for JsValue {
    fn clone(&self) -> Self {
        let env = self.env.into_raw() as napi_env;
        let _: u32 = call(|output| unsafe { napi_reference_ref(env, self.raw, output) });

        Self {
            raw: self.raw,
            env: self.env,
            _marker: PhantomData,
        }
    }
}

impl Drop for JsValue {
    fn drop(&mut self) {
        let env = self.env.into_raw() as napi_env;
        let mut count = 0;
        let status = unsafe { napi_reference_unref(env, self.raw, &mut count) };

        if status == Status::napi_ok && count == 0 {
            unsafe {
                napi_delete_reference(env, self.raw);
            }
        }
    }
}
