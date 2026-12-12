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
    sys::abi::{HandleScope, TransportError, call, checked},
};
use napi_sys::{
    Status, ValueType, napi_create_double, napi_create_object, napi_create_reference,
    napi_create_string_utf8, napi_delete_reference, napi_env, napi_get_boolean,
    napi_get_named_property, napi_get_reference_value, napi_get_undefined, napi_get_value_bool,
    napi_get_value_double, napi_get_value_string_utf8, napi_open_handle_scope, napi_ref,
    napi_reference_ref, napi_reference_unref, napi_status, napi_typeof, napi_value, napi_valuetype,
};

/// A non-owning handle to a Node-API environment.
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
    /// Allocates data shared by the addon's entry points until environment cleanup.
    ///
    /// # Safety
    /// `env` must be the live Node environment on its owning thread.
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

    /// Borrows the cached callback data.
    ///
    /// # Safety
    /// The borrow must end before Node starts cleaning up this environment.
    pub unsafe fn static_data<T: 'static>(&self) -> Option<&T> {
        let kind = unsafe { self.1.cast::<TypeId>().as_ref()? };
        (*kind == TypeId::of::<T>()).then(|| unsafe { &(*self.1.cast::<CallbackData<T>>()).state })
    }

    /// # Safety
    /// `raw` must be a live Node environment on its owning thread; `data` must
    /// be null or callback data allocated for it by `allocate_static_data`.
    /// Neither handle may be used after environment cleanup begins.
    pub unsafe fn from_raw(raw: napi_env, data: *mut c_void) -> Self {
        Self(raw as usize, data, PhantomData)
    }

    pub fn into_raw(self) -> usize {
        self.0
    }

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

#[derive(Debug)]
pub struct JsValue {
    raw: napi_ref,
    env: JsEnv,
    _marker: PhantomData<Rc<()>>,
}

impl JsValue {
    pub(crate) fn number(js: JsEnv, value: f64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_create_double(env, value, output)
        })
    }

    pub(crate) fn i64(js: JsEnv, value: i64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_create_bigint_int64(env, value, output)
        })
    }

    pub(crate) fn u64(js: JsEnv, value: u64) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_create_bigint_uint64(env, value, output)
        })
    }

    pub fn i128(js: JsEnv, value: i128) -> Self {
        Self::bigint_from_words(js, value.is_negative(), value.unsigned_abs())
    }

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

    pub fn string(js: JsEnv, value: &str) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_create_string_utf8(env, value.as_ptr().cast(), value.len() as isize, output)
        })
    }

    pub(crate) fn boolean(js: JsEnv, value: bool) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_get_boolean(env, value, output)
        })
    }

    pub(crate) fn symbol(js: JsEnv, description: Option<&str>) -> Self {
        Self::new(js, |env, output| {
            let description = description.map_or(ptr::null_mut(), |text| {
                call(|result| unsafe {
                    napi_create_string_utf8(env, text.as_ptr().cast(), text.len() as isize, result)
                })
            });
            unsafe { napi_sys::napi_create_symbol(env, description, output) }
        })
    }

    pub(crate) fn null(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe {
            napi_sys::napi_get_null(env, output)
        })
    }

    pub(crate) fn undefined(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe { napi_get_undefined(env, output) })
    }

    pub(crate) fn object(js: JsEnv) -> Self {
        Self::new(js, |env, output| unsafe { napi_create_object(env, output) })
    }

    pub(in crate::sys) fn new(
        js: JsEnv,
        create: impl FnOnce(napi_env, *mut napi_value) -> napi_status,
    ) -> Self {
        let env = js.into_raw() as napi_env;
        let _scope = HandleScope {
            env,
            raw: call(|output| unsafe { napi_open_handle_scope(env, output) }),
        };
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

    pub fn env(&self) -> JsEnv {
        self.env
    }

    pub(crate) fn with_value<T>(&self, read: impl FnOnce(napi_env, napi_value) -> T) -> T {
        let env = self.env.into_raw() as napi_env;
        let _scope = HandleScope {
            env,
            raw: call(|output| unsafe { napi_open_handle_scope(env, output) }),
        };
        let value = self.value(env);

        read(env, value)
    }

    pub(in crate::sys) fn value(&self, env: napi_env) -> napi_value {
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

    pub fn as_f64(&self) -> Option<f64> {
        self.read(ValueType::napi_number, |env, value| {
            call(|output| unsafe { napi_get_value_double(env, value, output) })
        })
    }

    pub(crate) fn as_i64(&self) -> Option<i64> {
        self.with_value(|env, value| {
            let mut result = 0;
            let mut lossless = false;
            let status = unsafe {
                napi_sys::napi_get_value_bigint_int64(env, value, &mut result, &mut lossless)
            };
            (status == Status::napi_ok && lossless).then_some(result)
        })
    }

    pub(crate) fn as_u64(&self) -> Option<u64> {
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

    pub fn as_bool(&self) -> Option<bool> {
        self.read(ValueType::napi_boolean, |env, value| {
            call(|output| unsafe { napi_get_value_bool(env, value, output) })
        })
    }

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

    pub(crate) fn exception_message(&self) -> Option<String> {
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

    /// # Safety
    ///
    /// `raw` must be a valid `napi_value` belonging to `env` in an open handle
    /// scope on the current JavaScript thread.
    pub unsafe fn from_napi_value(raw: usize, env: JsEnv) -> Self {
        Self::new(env, |_, output| {
            unsafe {
                *output = raw as napi_value;
            }

            Status::napi_ok
        })
    }

    /// # Safety
    ///
    /// A handle scope for this environment must be open on the current thread.
    /// The returned value must not be used after that scope closes.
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
