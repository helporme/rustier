//! Low-level handles for WebAssembly environments and JavaScript values.

use crate::{JsValueType, imports::*};
use std::{marker::PhantomData, rc::Rc};

/// The JavaScript environment of the current WebAssembly instance.
///
/// All values in this instance belong to the same environment.
#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv(PhantomData<Rc<()>>);

impl JsEnv {
    pub(crate) fn current() -> Self {
        Self(PhantomData)
    }
}

/// An owned slot in the instance's JavaScript value table.
///
/// Cloning the handle allocates a separate slot for the same value.
/// Dropping the handle makes its slot available for reuse.
#[derive(Debug)]
#[repr(transparent)]
pub struct JsValue(u32, PhantomData<Rc<()>>);

impl JsValue {
    /// Creates a JavaScript number from `value`.
    pub fn number(_env: JsEnv, value: f64) -> Self {
        Self(unsafe { __rustier_js_new_number(value) }, PhantomData)
    }

    /// Creates a bigint from a signed 64-bit integer.
    pub fn i64(_env: JsEnv, value: i64) -> Self {
        Self(unsafe { __rustier_js_new_i64(value) }, PhantomData)
    }

    /// Creates a bigint from an unsigned 64-bit integer.
    pub fn u64(_env: JsEnv, value: u64) -> Self {
        Self(unsafe { __rustier_js_new_u64(value) }, PhantomData)
    }

    /// Creates a bigint from a signed 128-bit integer.
    pub fn i128(_env: JsEnv, value: i128) -> Self {
        let raw = unsafe { __rustier_js_new_i128(value as u64, (value >> 64) as i64) };
        Self(raw, PhantomData)
    }

    /// Creates a bigint from an unsigned 128-bit integer.
    pub fn u128(_env: JsEnv, value: u128) -> Self {
        let raw = unsafe { __rustier_js_new_u128(value as u64, (value >> 64) as u64) };
        Self(raw, PhantomData)
    }

    /// Copies `value` into a JavaScript string.
    pub fn string(_env: JsEnv, value: &str) -> Self {
        Self(
            unsafe { __rustier_js_new_string(value.as_ptr(), value.len()) },
            PhantomData,
        )
    }

    /// Returns the JavaScript boolean corresponding to `value`.
    pub fn boolean(_env: JsEnv, value: bool) -> Self {
        Self(unsafe { __rustier_js_new_boolean(value) }, PhantomData)
    }

    /// Creates a fresh symbol, optionally giving it a description.
    pub fn symbol(_env: JsEnv, description: Option<&str>) -> Self {
        let text = description.unwrap_or_default();
        Self(
            unsafe { __rustier_js_new_symbol(text.as_ptr(), text.len(), description.is_some()) },
            PhantomData,
        )
    }

    /// Returns the JavaScript value `null`.
    pub fn null(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_null() }, PhantomData)
    }

    /// Returns the JavaScript value `undefined`.
    pub fn undefined(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_undefined() }, PhantomData)
    }

    /// Creates a new JavaScript object with no own properties.
    pub fn object(_env: JsEnv) -> Self {
        Self(unsafe { __rustier_js_new_object() }, PhantomData)
    }

    /// Returns the borrowed slot index without releasing the slot.
    ///
    /// Keep this handle alive until the last use of the index. To transfer
    /// ownership instead, use [`into_raw`](Self::into_raw).
    pub fn as_raw(&self) -> u32 {
        self.0
    }

    /// Returns the environment that owns this value.
    pub fn env(&self) -> JsEnv {
        JsEnv::current()
    }

    pub fn with_local<T>(&self, read: impl FnOnce(&Self) -> T) -> T {
        read(self)
    }

    pub fn own(&self) -> Self {
        self.clone()
    }

    /// Returns the type of the value without converting it.
    pub fn type_of(&self) -> JsValueType {
        unsafe { __rustier_js_type_of(self.0) }
    }

    /// Returns the number as an `f64`, or `None` for other types.
    pub fn as_f64(&self) -> Option<f64> {
        (self.type_of() == JsValueType::Number).then(|| unsafe { __rustier_js_number(self.0) })
    }

    /// Returns the bigint as an `i64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_i64(&self) -> Option<i64> {
        let mut invalid = 0;
        let value = unsafe { __rustier_js_i64(self.0, &mut invalid) };
        (invalid == 0).then_some(value)
    }

    /// Returns the bigint as a `u64`, or `None` if it is out of range
    /// or the value is not a bigint.
    pub fn as_u64(&self) -> Option<u64> {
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

    /// Returns the boolean, or `None` for other types.
    pub fn as_bool(&self) -> Option<bool> {
        (self.type_of() == JsValueType::Boolean).then(|| unsafe { __rustier_js_boolean(self.0) })
    }

    /// Copies the string into a new [`String`], or returns `None` for
    /// other types. Unpaired surrogates become U+FFFD.
    pub fn to_string(&self) -> Option<String> {
        let bytes = self.string_bytes().ok()?;
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        if bytes.len() >= 64 {
            simdutf8::basic::from_utf8(&bytes).ok()?;
            // The same bytes were validated above; retain their allocation.
            return Some(unsafe { String::from_utf8_unchecked(bytes) });
        }
        String::from_utf8(bytes).ok()
    }

    /// Copies a JavaScript string into a vector of UTF-8 bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a string or encoding fails.
    pub fn string_bytes(&self) -> Result<Vec<u8>, crate::JsHandleError> {
        if self.type_of() != JsValueType::String {
            return Err(crate::JsHandleError::Message("expected a string"));
        }
        let units = unsafe { __rustier_js_buffer_length(self.0) } as usize;
        let encode = |destination: &mut [u8]| -> Result<usize, crate::JsHandleError> {
            let mut failed = 0;
            let written = unsafe {
                __rustier_js_string_into(
                    self.0,
                    destination.as_mut_ptr(),
                    destination.len(),
                    &mut failed,
                )
            };
            if failed != 0 {
                return Err(unsafe { Self::from_raw(written) }.into());
            }
            Ok(written as usize)
        };
        if units <= 32 {
            // Encode small strings on the stack, then allocate exactly once.
            let mut local = [0; 3 * 32];
            let written = encode(&mut local)?;
            return Ok(local[..written.min(local.len())].to_vec());
        }

        let mut bytes = Vec::new();
        // A UTF-16 code unit needs at most three UTF-8 bytes, including
        // replacement of unpaired surrogates. Fall back to an exact allocation
        // when there isn't space for the upper bound.
        let Some(capacity) = units
            .checked_mul(3)
            .filter(|&n| n <= u32::MAX as usize && bytes.try_reserve_exact(n).is_ok())
        else {
            let encoded = Self(unsafe { __rustier_js_string_encode(self.0) }, PhantomData);
            return encoded
                .result_bytes()
                .ok_or(crate::JsHandleError::Message("expected a result buffer"));
        };
        bytes.resize(capacity, 0);
        let written = encode(&mut bytes)?;
        bytes.truncate(written);
        bytes.shrink_to_fit();
        Ok(bytes)
    }

    /// Copies the bytes of a `Uint8Array` produced by a generated adapter.
    ///
    /// This expects a result buffer, not an arbitrary JavaScript object.
    /// Returns `None` if storage for the copy cannot be allocated.
    pub fn result_bytes(&self) -> Option<Vec<u8>> {
        let length = unsafe { __rustier_js_buffer_length(self.0) } as usize;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length).ok()?;
        bytes.resize(length, 0);

        unsafe {
            __rustier_js_buffer_copy(self.0, bytes.as_mut_ptr(), bytes.len());
        }

        Some(bytes)
    }

    /// Reads the `message` property of an exception.
    ///
    /// Returns `None` if the property is absent, is not a string or
    /// throws an exception when read.
    pub fn exception_message(&self) -> Option<String> {
        Self(
            unsafe { __rustier_js_exception_message(self.0) },
            PhantomData,
        )
        .to_string()
    }

    /// Consumes the handle and transfers ownership of its slot to the caller.
    ///
    /// The caller must release the slot or pass it to [`Self::from_raw`]
    /// to avoid leaking the reference.
    ///
    /// # Examples
    ///
    /// ```
    /// use rustier_sys::{JsValue, abi};
    ///
    /// let raw = JsValue::number(abi::env(), 2.0).into_raw();
    /// // SAFETY: We still own the slot and have not released it.
    /// let value = unsafe { JsValue::from_raw(raw) };
    /// assert_eq!(value.as_f64(), Some(2.0));
    /// ```
    pub fn into_raw(self) -> u32 {
        let raw = self.0;

        std::mem::forget(self);

        raw
    }

    /// # Safety
    /// The caller must keep this instance's slot live for the whole borrow.
    pub unsafe fn borrow_raw(raw: &u32) -> &Self {
        // A shared reference to the transparent handle cannot release the slot.
        unsafe { &*std::ptr::from_ref(raw).cast::<Self>() }
    }

    /// Takes ownership of a slot without copying the value.
    ///
    /// # Safety
    ///
    /// `raw` must identify a live slot transferred to the caller by this
    /// instance on its owning thread. No other owner may release the slot.
    /// In particular, a borrowed index from [`Self::as_raw`] is insufficient.
    pub unsafe fn from_raw(raw: u32) -> Self {
        Self(raw, PhantomData)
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
