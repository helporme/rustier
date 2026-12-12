//! Low-level handles for WebAssembly environments and JavaScript values.

use crate::{JsValueType, sys::abi::*};
use std::{marker::PhantomData, rc::Rc};

#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv(PhantomData<Rc<()>>);

impl JsEnv {
    pub(crate) fn current() -> Self {
        Self(PhantomData)
    }
}

#[derive(Debug)]
pub struct JsValue(u32, PhantomData<Rc<()>>);

impl JsValue {
    pub(crate) fn number(_env: JsEnv, value: f64) -> Self {
        Self(unsafe { __rustier_js_new_number(value) }, PhantomData)
    }

    pub(crate) fn i64(_env: JsEnv, value: i64) -> Self {
        Self(unsafe { __rustier_js_new_i64(value) }, PhantomData)
    }

    pub(crate) fn u64(_env: JsEnv, value: u64) -> Self {
        Self(unsafe { __rustier_js_new_u64(value) }, PhantomData)
    }

    pub fn i128(_env: JsEnv, value: i128) -> Self {
        let raw = unsafe { __rustier_js_new_i128(value as u64, (value >> 64) as i64) };
        Self(raw, PhantomData)
    }

    pub fn u128(_env: JsEnv, value: u128) -> Self {
        let raw = unsafe { __rustier_js_new_u128(value as u64, (value >> 64) as u64) };
        Self(raw, PhantomData)
    }

    pub fn string(_env: JsEnv, value: &str) -> Self {
        Self(
            unsafe { __rustier_js_new_string(value.as_ptr(), value.len()) },
            PhantomData,
        )
    }

    pub(crate) fn boolean(_env: JsEnv, value: bool) -> Self {
        Self(unsafe { __rustier_js_new_boolean(value) }, PhantomData)
    }

    pub(crate) fn symbol(_env: JsEnv, description: Option<&str>) -> Self {
        let text = description.unwrap_or_default();
        Self(
            unsafe { __rustier_js_new_symbol(text.as_ptr(), text.len(), description.is_some()) },
            PhantomData,
        )
    }

    pub(crate) fn null(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_null() }, PhantomData)
    }

    pub(crate) fn undefined(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_undefined() }, PhantomData)
    }

    pub(crate) fn object(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_new_object() }, PhantomData)
    }

    /// Borrows the value's slot in this Wasm instance without transferring it
    /// to JavaScript. The handle must stay alive while the slot is in use.
    pub fn as_raw(&self) -> u32 {
        self.0
    }

    pub fn env(&self) -> JsEnv {
        JsEnv::current()
    }

    pub fn type_of(&self) -> JsValueType {
        unsafe { __rustier_js_type_of(self.0) }
    }

    pub fn as_f64(&self) -> Option<f64> {
        (self.type_of() == JsValueType::Number).then(|| unsafe { __rustier_js_number(self.0) })
    }

    pub(crate) fn as_i64(&self) -> Option<i64> {
        let mut invalid = 0;
        let value = unsafe { __rustier_js_i64(self.0, &mut invalid) };
        (invalid == 0).then_some(value)
    }

    pub(crate) fn as_u64(&self) -> Option<u64> {
        let mut invalid = 0;
        let value = unsafe { __rustier_js_u64(self.0, &mut invalid) };
        (invalid == 0).then_some(value)
    }

    pub(super) fn bigint_parts(&self) -> Option<(bool, u128)> {
        let mut words = [0u64; 2];
        let sign = unsafe { __rustier_js_bigint_two_words(self.0, &mut words) };
        (sign >= 0).then(|| {
            (
                sign != 0,
                (u128::from(words[1]) << 64) | u128::from(words[0]),
            )
        })
    }

    pub fn as_bool(&self) -> Option<bool> {
        (self.type_of() == JsValueType::Boolean).then(|| unsafe { __rustier_js_boolean(self.0) })
    }

    pub fn to_string(&self) -> Option<String> {
        if self.type_of() != JsValueType::String {
            return None;
        }

        let encoded = Self(unsafe { __rustier_js_string_encode(self.0) }, PhantomData);
        let length = unsafe { __rustier_js_buffer_length(encoded.0) } as usize;
        let mut bytes = vec![0; length];

        unsafe {
            __rustier_js_buffer_copy(encoded.0, bytes.as_mut_ptr(), bytes.len());
        }

        drop(encoded);

        Some(String::from_utf8(bytes).expect("JavaScript encoder returned invalid UTF-8"))
    }

    pub(crate) fn exception_message(&self) -> Option<String> {
        Self(
            unsafe { __rustier_js_exception_message(self.0) },
            PhantomData,
        )
        .to_string()
    }

    pub fn into_raw(self) -> u32 {
        let raw = self.0;

        std::mem::forget(self);

        raw
    }

    /// # Safety
    ///
    /// `raw` must be a live handle transferred by [`Self::into_raw`] in this
    /// Wasm instance. Each transferred owner may be reconstructed only once,
    /// on the owning JavaScript thread.
    pub unsafe fn from_raw(raw: u32) -> Self {
        Self(raw, PhantomData)
    }

    /// # Safety
    ///
    /// `raw` must refer to a live value in this Wasm instance for the duration
    /// of the call. The call must be made on its owning JavaScript thread.
    pub unsafe fn clone_from_raw(raw: u32) -> Self {
        Self(unsafe { __rustier_js_clone_ref(raw) }, PhantomData)
    }
}

impl Clone for JsValue {
    fn clone(&self) -> Self {
        Self(unsafe { __rustier_js_clone_ref(self.0) }, PhantomData)
    }
}

impl Drop for JsValue {
    fn drop(&mut self) {
        unsafe {
            __rustier_js_drop_ref(self.0);
        }
    }
}
