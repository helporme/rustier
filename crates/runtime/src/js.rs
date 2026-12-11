//! JavaScript environments and values.

use std::marker::PhantomData;

use crate::{
    JsCallError,
    js_call::expose_handle,
    rust_handles::{HandleMut, HandleRef, RustHandle},
    transport::{JsEnvHandle, JsTypedArrayHandle, JsValueHandle},
};

pub use crate::transport::{JsTypedArrayKind, JsValueType};
pub use crate::{FromJs, ToJs};

mod sealed {
    pub trait TypedArrayElement {}
}

/// A Rust number with a corresponding JavaScript typed-array element kind.
pub trait JsTypedArrayElement: sealed::TypedArrayElement + Copy + Default {
    #[doc(hidden)]
    const KIND: JsTypedArrayKind;
}

macro_rules! typed_array_elements {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl sealed::TypedArrayElement for $ty {}
        impl JsTypedArrayElement for $ty {
            const KIND: JsTypedArrayKind = JsTypedArrayKind::$kind;
        }
    )+};
}

typed_array_elements!(
    i8 => I8, u8 => U8, i16 => I16, u16 => U16, i32 => I32, u32 => U32,
    i64 => I64, u64 => U64, f32 => F32, f64 => F64,
);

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

    /// Allocates a zero-initialized buffer without executing JavaScript.
    pub fn new_typed_array<T: JsTypedArrayElement>(
        &self,
        len: usize,
    ) -> Result<JsTypedArray<T>, JsCallError> {
        Ok(JsTypedArray {
            handle: self.0.new_typed_array(T::KIND, len)?,
            marker: PhantomData,
        })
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

    /// Returns a handle to a live, registered typed array of the requested
    /// element type, without copying its contents.
    pub fn as_typed_array<T: JsTypedArrayElement>(&self) -> Option<JsTypedArray<T>> {
        JsTypedArray::from_js(self.clone()).ok()
    }

    /// Returns a typed owner of a Rustier handle from this bridge.
    /// A move or a conflicting borrow can still prevent access to its value.
    pub fn as_rust_value<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        RsValueHandle::from_js(self.clone()).ok()
    }

    /// Alias for [`Self::as_rust_value`].
    pub fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        self.as_rust_value()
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

    /// Reads an own property, invoking its getter if present. An inherited
    /// property is absent, and an own `undefined` value is still present.
    pub fn own_field(&self, key: &str) -> Result<Option<Self>, JsCallError> {
        Ok(self.handle.own_field(key)?.map(Into::into))
    }

    /// Defines a writable, enumerable, configurable own data property
    /// without invoking an inherited setter.
    pub fn define_field(&self, key: &str, value: &Self) -> Result<(), JsCallError> {
        Ok(self.handle.define_field(key, &value.handle)?)
    }

    pub(crate) fn set_array_index(&self, index: u32, value: &Self) -> Result<(), JsCallError> {
        Ok(self.handle.set_array_index(index, &value.handle)?)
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

/// A typed buffer managed by Rustier. After exposing it to JavaScript, release
/// it with `free`; dropping a Rust view does not invalidate JavaScript aliases.
#[derive(Debug)]
pub struct JsTypedArray<T: JsTypedArrayElement> {
    handle: JsTypedArrayHandle,
    marker: PhantomData<T>,
}

impl<T: JsTypedArrayElement> JsTypedArray<T> {
    /// Returns the number of elements when this view was obtained.
    pub fn len(&self) -> usize {
        self.handle.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handle.is_empty()
    }

    pub fn byte_len(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }

    pub fn as_ptr(&self) -> *const T {
        self.handle.ptr().cast()
    }

    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.handle.mut_ptr().cast()
    }

    /// # Safety
    /// The allocation must remain live and attached for the lifetime of the
    /// slice. No other access may write to its region during that lifetime,
    /// including from JavaScript or from another descriptor.
    pub unsafe fn as_slice(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.as_ptr(), self.len()) }
    }

    /// # Safety
    /// The allocation must remain live and attached for the lifetime of the
    /// slice. No other access may read or write its region during that lifetime,
    /// including from JavaScript or from another descriptor.
    pub unsafe fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.as_mut_ptr(), self.len()) }
    }

    /// Releases the backing storage.
    ///
    /// # Safety
    /// No Rust borrow or JavaScript view of this storage may be used afterward.
    pub unsafe fn free(self) -> Result<(), JsCallError> {
        Ok(unsafe { self.handle.free()? })
    }
}

impl<T: JsTypedArrayElement> ToJs for JsTypedArray<T> {
    fn to_js(mut self, env: JsEnv) -> Result<JsValue, JsCallError> {
        (&mut self).to_js(env)
    }
}

impl<T: JsTypedArrayElement> ToJs for &mut JsTypedArray<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue, JsCallError> {
        Ok(self.handle.as_js_handle(env.into())?.into())
    }
}

impl<T: JsTypedArrayElement> FromJs for JsTypedArray<T> {
    fn from_js(value: JsValue) -> Result<Self, JsCallError> {
        let handle = JsTypedArrayHandle::from_js_handle(value.into())
            .filter(|handle| handle.kind() == T::KIND)
            .ok_or_else(|| {
                JsCallError::new("expected a live registered typed array of the requested kind")
            })?;
        Ok(Self {
            handle,
            marker: PhantomData,
        })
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

impl<T: 'static> FromJs for RsValueHandle<T> {
    fn from_js(value: JsValue) -> Result<Self, JsCallError> {
        let address = crate::js!(
            const value = @{value.clone()};
            if (__rustier_has_handle(value)) {
                return value[" __UNSAFE_ptr"];
            }
        )
        .at(value.env())?
        .as_usize()
        .ok_or_else(|| JsCallError::new("expected a registered Rust handle"))?;

        // The brand identifies an immutable pointer, and `value` roots its
        // JavaScript owner until we acquire our own reference.
        let handle = unsafe { RustHandle::clone_from_raw(address) };
        if !handle.is::<T>() {
            return Err(JsCallError::new(format!(
                "expected Rust handle for `{}`",
                std::any::type_name::<T>()
            )));
        }

        Ok(Self {
            handle,
            marker: PhantomData,
        })
    }
}

impl<T: 'static> ToJs for RsValueHandle<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue, JsCallError> {
        expose_handle(self.handle, env)
    }
}
