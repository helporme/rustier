//! JavaScript environments and values.

use std::marker::PhantomData;

use crate::{
    rust_handles::{HandleMut, HandleRef, RustHandle},
    transport::{JsEnvHandle, JsTypedArrayHandle, JsValueHandle},
};

pub use crate::transport::{JsTypedArrayKind, JsValueType};
pub use crate::{FromJs, ToJs};

/// A non-owning handle to a JavaScript environment.
#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv(JsEnvHandle);

impl JsEnv {
    /// Creates a JavaScript number.
    pub fn new_number(&self, value: f64) -> JsValue {
        self.0.new_number(value).into()
    }

    /// Creates a JavaScript string containing `value`.
    pub fn new_string(&self, value: impl AsRef<str>) -> JsValue {
        self.0.new_string(value.as_ref()).into()
    }

    /// Creates a unique JavaScript symbol with an optional description.
    pub fn new_symbol(&self, description: Option<&str>) -> JsValue {
        self.0.new_symbol(description).into()
    }

    /// Creates a JavaScript boolean.
    pub fn new_boolean(&self, value: bool) -> JsValue {
        self.0.new_boolean(value).into()
    }

    /// Returns the JavaScript `null` value.
    pub fn null(&self) -> JsValue {
        self.0.null().into()
    }

    /// Returns the JavaScript `undefined` value.
    pub fn undefined(&self) -> JsValue {
        self.0.undefined().into()
    }

    /// Creates an empty JavaScript object.
    pub fn new_object(&self) -> JsValue {
        self.0.new_object().into()
    }
}

impl From<JsEnvHandle> for JsEnv {
    fn from(handle: JsEnvHandle) -> Self {
        Self(handle)
    }
}

impl From<JsEnv> for JsEnvHandle {
    fn from(js: JsEnv) -> Self {
        js.0
    }
}

/// An owned handle to a JavaScript value.
///
/// The value behind the handle may be garbage-collected once no handles or
/// other JavaScript references keep it alive.
#[derive(Debug, Clone)]
pub struct JsValue {
    handle: JsValueHandle,
}

impl JsValue {
    /// The environment this value belongs to.
    pub fn env(&self) -> JsEnv {
        self.handle.env().into()
    }

    /// Gets the metadata for a live array allocated by this Rustier bridge.
    pub fn as_typed_array(&self) -> Option<JsTypedArray<'_>> {
        let allocation = crate::js!(return __rustier_get_typed_array(@{self.clone()}))
            .at(self.env())
            .ok()?;
        if allocation.type_of() == JsValueType::Undefined {
            return None;
        }

        Some(JsTypedArray {
            handle: allocation.handle.typed_array_handle()?,
            marker: PhantomData,
        })
    }

    /// Returns a typed owner of a Rustier handle from this bridge.
    /// A move or a conflicting borrow can still prevent access to its value.
    pub fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        let address = crate::js!(
            const value = @{self.clone()};
            if (__rustier_has_handle(value)) {
                return value[" __UNSAFE_ptr"];
            }
        )
        .at(self.env())
        .ok()?
        .as_usize()?;

        // Only this bridge's branded objects can return an address. Their pointer
        // is immutable, and `self` roots the JS owner until we acquire our own Rc.
        let handle = unsafe { RustHandle::clone_from_raw(address) };
        handle.is::<T>().then_some(RsValueHandle {
            handle,
            marker: PhantomData,
        })
    }

    /// Whether this is a Rustier handle created for `T`, even if `T` has been moved.
    pub fn is_rust_handle<T: 'static>(&self) -> bool {
        self.as_rust_handle::<T>().is_some()
    }

    /// The type of this value without converting it.
    pub fn type_of(&self) -> JsValueType {
        self.handle.type_of()
    }

    /// The number, or `None` if this is not a JavaScript number.
    pub fn as_f64(&self) -> Option<f64> {
        self.handle.as_f64()
    }

    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|value| value as f32)
    }

    pub fn as_i128(&self) -> Option<i128> {
        self.handle.as_i128()
    }

    pub fn as_u128(&self) -> Option<u128> {
        self.handle.as_u128()
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.handle.as_i64()
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.handle.as_u64()
    }

    pub fn as_usize(&self) -> Option<usize> {
        self.as_u64()?.try_into().ok()
    }

    pub fn as_i16(&self) -> Option<i16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i16::MIN as f64
            && value <= i16::MAX as f64)
            .then_some(value as i16)
    }

    pub fn as_i32(&self) -> Option<i32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i32::MIN as f64
            && value <= i32::MAX as f64)
            .then_some(value as i32)
    }

    pub fn as_u16(&self) -> Option<u16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u16::MIN as f64
            && value <= u16::MAX as f64)
            .then_some(value as u16)
    }

    pub fn as_u32(&self) -> Option<u32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u32::MIN as f64
            && value <= u32::MAX as f64)
            .then_some(value as u32)
    }

    /// The boolean, or `None` if this is not a JavaScript boolean.
    pub fn as_bool(&self) -> Option<bool> {
        self.handle.as_bool()
    }

    /// Copies the string into a Rust [`String`], or returns `None` if this is
    /// not a JavaScript string.
    ///
    /// Note that unpaired UTF-16 surrogates are replaced with U+FFFD.
    pub fn to_string(&self) -> Option<String> {
        self.handle.to_string()
    }
}

impl From<JsValueHandle> for JsValue {
    fn from(handle: JsValueHandle) -> Self {
        Self { handle }
    }
}

impl From<JsValue> for JsValueHandle {
    fn from(value: JsValue) -> Self {
        value.handle
    }
}

/// Metadata for a registered array. Keeping this descriptor alive does not
/// prevent JavaScript from freeing or detaching the allocation.
#[derive(Debug)]
pub struct JsTypedArray<'a> {
    handle: JsTypedArrayHandle,
    marker: PhantomData<&'a JsValue>,
}

impl JsTypedArray<'_> {
    pub fn kind(&self) -> JsTypedArrayKind {
        self.handle.kind
    }

    pub fn byte_len(&self) -> usize {
        self.handle.byte_len
    }

    pub fn as_ptr(&self) -> *const u8 {
        self.handle.data.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.handle.data.as_ptr()
    }

    /// # Safety
    /// The allocation must remain live and attached for the lifetime of the
    /// slice. No other access may write to its region during that lifetime,
    /// including from JavaScript or from another descriptor.
    pub unsafe fn as_bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.as_ptr(), self.byte_len()) }
    }

    /// # Safety
    /// The allocation must remain live and attached for the lifetime of the
    /// slice. No other access may read or write its region during that lifetime,
    /// including from JavaScript or from another descriptor.
    pub unsafe fn as_bytes_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.as_mut_ptr(), self.byte_len()) }
    }
}

/// A typed owner of a Rust value shared with JavaScript.
pub struct RsValueHandle<T> {
    handle: RustHandle,
    marker: PhantomData<T>,
}

impl<T: 'static> RsValueHandle<T> {
    /// Borrows the value unless it was moved or is mutably borrowed.
    pub fn borrow(&self) -> Option<HandleRef<'_, T>> {
        self.handle.borrow().ok()
    }

    /// Borrows the value exclusively unless it was moved or is already borrowed.
    pub fn borrow_mut(&self) -> Option<HandleMut<'_, T>> {
        self.handle.borrow_mut().ok()
    }

    /// Moves the value out once, provided there are no outstanding borrows.
    pub fn take(&self) -> Option<T> {
        self.handle.take().ok()
    }
}
