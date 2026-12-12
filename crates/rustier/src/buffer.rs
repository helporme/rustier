mod allocation;
mod element;

use crate::{FromJs, JsCallError, JsEnv, JsValue, ToJs, sys::buffer as buffer_imp};
pub use allocation::Allocation;
pub(crate) use allocation::Storage;
pub(crate) use element::for_buffer_elements;
pub use element::{JsBufferElement, JsBufferKind};
use std::marker::PhantomData;

/// A Rustier buffer exposed to JavaScript as a zero-copy typed array view.
/// After exposing it, release it with `free`; dropping a Rust view does not
/// invalidate JavaScript aliases.
#[derive(Debug)]
pub struct JsBuffer<T: JsBufferElement> {
    inner: buffer_imp::JsBuffer,
    marker: PhantomData<T>,
}

impl<T: JsBufferElement> JsBuffer<T> {
    /// Allocates a zero-initialized buffer without executing JavaScript.
    pub fn new(env: JsEnv, len: usize) -> Result<Self, JsCallError> {
        Ok(Self {
            inner: buffer_imp::JsBuffer::new(env.inner, T::KIND, len)?,
            marker: PhantomData,
        })
    }

    /// Transfers the allocation to a buffer without copying its elements.
    /// Only initialized elements are visible to JavaScript.
    pub fn from_allocation(env: JsEnv, allocation: Allocation<T>) -> Result<Self, JsCallError> {
        Ok(Self {
            inner: buffer_imp::JsBuffer::from_allocation(env.inner, allocation)?,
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
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn byte_len(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }

    pub fn as_ptr(&self) -> *const T {
        self.inner.ptr().cast()
    }

    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.inner.mut_ptr().cast()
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
        Ok(unsafe { self.inner.free()? })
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
        Ok(JsValue {
            inner: self.inner.as_js_handle(env.inner)?,
        })
    }
}

impl<T: JsBufferElement> FromJs for JsBuffer<T> {
    fn from_js(value: JsValue) -> Result<Self, JsCallError> {
        let handle = buffer_imp::JsBuffer::from_js_handle(value.inner)
            .filter(|handle| handle.kind() == T::KIND)
            .ok_or_else(|| {
                JsCallError::new("expected a live Rustier buffer of the requested kind")
            })?;
        Ok(Self {
            inner: handle,
            marker: PhantomData,
        })
    }
}
