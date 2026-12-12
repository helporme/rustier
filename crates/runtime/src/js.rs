//! JavaScript environments and values.

use std::marker::PhantomData;

use crate::{
    Allocation, JsCallError,
    js_call::expose_handle,
    rust_handles::{HandleMut, HandleRef, RustHandle},
    transport::{JsBufferHandle, JsEnvHandle, JsValueHandle},
};

pub use crate::transport::{JsBufferKind, JsValueType};
pub use crate::{FromJs, ToJs};

mod sealed {
    pub trait BufferElement {}
}

/// A Rust number that can be stored in a Rustier buffer.
pub trait JsBufferElement: sealed::BufferElement + Copy + Default {
    #[doc(hidden)]
    const KIND: JsBufferKind;
}

macro_rules! buffer_elements {
    ($($ty:ty => $kind:ident),+ $(,)?) => {$(
        impl sealed::BufferElement for $ty {}
        impl JsBufferElement for $ty {
            const KIND: JsBufferKind = JsBufferKind::$kind;
        }
    )+};
}

macro_rules! for_buffer_elements {
    ($apply:ident) => {
        $apply!(
            i8 => I8, u8 => U8, i16 => I16, u16 => U16, i32 => I32, u32 => U32,
            i64 => I64, u64 => U64, f32 => F32, f64 => F64,
        );
    };
}
pub(crate) use for_buffer_elements;
for_buffer_elements!(buffer_elements);

/// A non-owning handle to a JavaScript environment.
#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnv(JsEnvHandle);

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
    /// Creates a JavaScript number.
    pub fn number(env: JsEnv, value: impl Into<f64>) -> Self {
        JsValueHandle::number(env.into(), value.into()).into()
    }

    /// Creates a JavaScript string containing `value`.
    pub fn string(env: JsEnv, value: impl AsRef<str>) -> Self {
        JsValueHandle::string(env.into(), value.as_ref()).into()
    }

    /// Creates a unique JavaScript symbol with an optional description.
    pub fn symbol(env: JsEnv, description: Option<&str>) -> Self {
        JsValueHandle::symbol(env.into(), description).into()
    }

    /// Creates a JavaScript boolean.
    pub fn boolean(env: JsEnv, value: bool) -> Self {
        JsValueHandle::boolean(env.into(), value).into()
    }

    /// Returns the JavaScript `null` value.
    pub fn null(env: JsEnv) -> Self {
        JsValueHandle::null(env.into()).into()
    }

    /// Returns the JavaScript `undefined` value.
    pub fn undefined(env: JsEnv) -> Self {
        JsValueHandle::undefined(env.into()).into()
    }

    /// Creates an empty JavaScript object.
    pub fn object(env: JsEnv) -> Self {
        JsValueHandle::object(env.into()).into()
    }

    /// The environment this value belongs to.
    pub fn env(&self) -> JsEnv {
        self.handle.env().into()
    }

    /// Returns a handle to a live Rustier buffer of the requested
    /// element type, without copying its contents.
    pub fn as_buffer<T: JsBufferElement>(&self) -> Option<JsBuffer<T>> {
        JsBuffer::from_js(self.clone()).ok()
    }

    /// Returns a typed owner of a Rustier handle from this bridge.
    /// A move or a conflicting borrow can still prevent access to its value.
    pub fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        RsValueHandle::from_js(self.clone()).ok()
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

/// A Rustier buffer exposed to JavaScript as a zero-copy typed array view.
/// After exposing it, release it with `free`; dropping a Rust view does not
/// invalidate JavaScript aliases.
#[derive(Debug)]
pub struct JsBuffer<T: JsBufferElement> {
    handle: JsBufferHandle,
    marker: PhantomData<T>,
}

impl<T: JsBufferElement> JsBuffer<T> {
    /// Allocates a zero-initialized buffer without executing JavaScript.
    pub fn new(env: JsEnv, len: usize) -> Result<Self, JsCallError> {
        Ok(Self {
            handle: JsBufferHandle::new(env.into(), T::KIND, len)?,
            marker: PhantomData,
        })
    }

    /// Transfers the allocation to a buffer without copying its elements.
    /// Only initialized elements are visible to JavaScript.
    pub fn from_allocation(env: JsEnv, allocation: Allocation<T>) -> Result<Self, JsCallError> {
        Ok(Self {
            handle: JsBufferHandle::from_allocation(env.into(), allocation)?,
            marker: PhantomData,
        })
    }

    /// Allocates a Rustier buffer and copies the slice into it.
    pub fn new_from_slice(env: JsEnv, values: &[T]) -> Result<Self, JsCallError> {
        let mut buffer = Self::new(env, values.len())?;
        // The new buffer is still private to Rust.
        unsafe { buffer.as_mut_slice() }.copy_from_slice(values);
        Ok(buffer)
    }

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

    /// Releases the buffer and its backing storage.
    ///
    /// # Safety
    /// No Rust borrow or JavaScript view of this storage may be used afterward.
    pub unsafe fn free(self) -> Result<(), JsCallError> {
        Ok(unsafe { self.handle.free()? })
    }
}

/// Transfers owned storage to a Rustier buffer, boxing arrays and slices first.
pub trait ToJsBuffer<T: JsBufferElement>: Sized {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError>;

    /// Panics if the JavaScript environment rejects the allocation.
    fn to_js_buffer(self, env: JsEnv) -> JsBuffer<T> {
        self.try_to_js_buffer(env)
            .expect("failed to transfer buffer allocation")
    }
}

impl<T: JsBufferElement> ToJsBuffer<T> for Vec<T> {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError> {
        JsBuffer::from_allocation(env, self.into())
    }
}

impl<T: JsBufferElement> ToJsBuffer<T> for Box<[T]> {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError> {
        JsBuffer::from_allocation(env, self.into())
    }
}

impl<T: JsBufferElement, const N: usize> ToJsBuffer<T> for [T; N] {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError> {
        Box::<[T]>::from(self).try_to_js_buffer(env)
    }
}

impl<T: JsBufferElement> ToJsBuffer<T> for &[T] {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError> {
        Box::<[T]>::from(self).try_to_js_buffer(env)
    }
}

impl<T: JsBufferElement> ToJs for JsBuffer<T> {
    fn to_js(mut self, env: JsEnv) -> Result<JsValue, JsCallError> {
        (&mut self).to_js(env)
    }
}

impl<T: JsBufferElement> ToJs for &mut JsBuffer<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue, JsCallError> {
        Ok(self.handle.as_js_handle(env.into())?.into())
    }
}

impl<T: JsBufferElement> FromJs for JsBuffer<T> {
    fn from_js(value: JsValue) -> Result<Self, JsCallError> {
        let handle = JsBufferHandle::from_js_handle(value.into())
            .filter(|handle| handle.kind() == T::KIND)
            .ok_or_else(|| {
                JsCallError::new("expected a live Rustier buffer of the requested kind")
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
