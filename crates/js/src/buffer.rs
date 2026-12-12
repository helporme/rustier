//! Sharing numeric data with JavaScript typed arrays.
//!
//! Use a [`JsBuffer`] to give Rust and JavaScript access to the same
//! storage. Use [`read_array`] and [`write_array`] instead to copy values
//! between a Rust collection and an ordinary JavaScript array.
//!
//! A [`Vec`] or boxed slice can give up its allocation to a buffer without
//! copying the elements. See [`ToJsBuffer`] for conversions from other types.

mod allocation;
mod array;

use crate::{JsCallError, JsEnv, JsValue};
pub use allocation::Allocation;
pub use array::{read_array, write_array};
use rustier_sys::buffer as buffer_imp;
pub use rustier_sys::{JsBufferElement, JsBufferKind, for_buffer_elements};
use std::marker::PhantomData;

/// A fixed-size sequence of elements shared with a JavaScript typed array.
///
/// The element type determines the kind of typed array. For example, a
/// `JsBuffer<i16>` is exposed as an `Int16Array`. The array and the buffer
/// refer to the same elements, so writes through either are visible to both.
///
/// Use [`as_value`](Self::as_value) to obtain the array, or
/// [`into_value`](Self::into_value) if you no longer need the Rust handle.
/// To recover a buffer from a [`JsValue`], use [`JsBuffer::try_from`] or
/// the methods on [`JsValueBufferExt`]. An arbitrary typed array of the
/// right kind is not a Rustier buffer.
///
/// # Lifetime of the storage
///
/// Dropping the Rust handle does not invalidate a typed array already
/// returned to JavaScript. Once the array has been exposed, call
/// [`free`](Self::free) in Rust or `free(array)` in JavaScript when both
/// sides have finished using the storage.
///
/// On WebAssembly, the allocation remains registered until it is freed.
/// Freeing it does not prevent JavaScript from indexing an old view. On
/// Node.js, freeing a buffer detaches its backing `ArrayBuffer`.
///
/// # Examples
///
/// Initializing a buffer before returning it to JavaScript:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsBuffer, JsCallError, JsEnv, JsValue};
///
/// fn squares(env: JsEnv) -> Result<JsValue, JsCallError> {
///     let mut buffer = JsBuffer::<u32>::new(env, 4)?;
///     // SAFETY: The new buffer has not been shared with JavaScript.
///     for (i, n) in unsafe { buffer.as_mut_slice() }.iter_mut().enumerate() {
///         *n = (i * i) as u32;
///     }
///     buffer.into_value(env)
/// }
/// ```
#[derive(Debug)]
pub struct JsBuffer<T: JsBufferElement> {
    inner: buffer_imp::JsBuffer,
    marker: PhantomData<T>,
}

impl<T: JsBufferElement> JsBuffer<T> {
    /// Creates a buffer containing `len` elements, all initialized to zero.
    ///
    /// # Errors
    ///
    /// Returns an error if the size in bytes exceeds [`isize::MAX`] or the
    /// runtime cannot allocate the buffer.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let buffer = JsBuffer::<u16>::new(env, 3)?;
    /// assert_eq!(buffer.len(), 3);
    /// assert_eq!(buffer.byte_len(), 6);
    /// # Ok(()) }
    /// ```
    pub fn new(env: JsEnv, len: usize) -> Result<Self, JsCallError> {
        Ok(Self {
            inner: buffer_imp::JsBuffer::new(env.into(), T::KIND, len)?,
            marker: PhantomData,
        })
    }

    /// Creates a buffer from an allocation without copying its elements.
    ///
    /// The length of the buffer is the length of `allocation`, not its
    /// capacity. The typed array does not include any spare capacity.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime cannot use the allocation. In
    /// particular, a Node.js host may disallow external array buffers.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let mut v = Vec::with_capacity(16);
    /// v.extend([1_u32, 2, 3]);
    /// let ptr = v.as_ptr();
    ///
    /// let buffer = JsBuffer::from_allocation(env, v.into())?;
    /// assert_eq!(buffer.as_ptr(), ptr);
    /// assert_eq!(buffer.len(), 3);
    /// # Ok(()) }
    /// ```
    pub fn from_allocation(env: JsEnv, allocation: Allocation<T>) -> Result<Self, JsCallError> {
        Ok(Self {
            inner: buffer_imp::JsBuffer::from_vec(env.into(), allocation.into_vec())?,
            marker: PhantomData,
        })
    }

    /// Creates a buffer by copying the elements of `values`.
    ///
    /// # Errors
    ///
    /// Returns an error if [`new`](Self::new) cannot allocate the buffer.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let mut bytes = [1_u8, 2, 3];
    /// let buffer = JsBuffer::new_from_slice(env, &bytes)?;
    /// bytes.fill(0);
    /// // SAFETY: The buffer is private and owns a separate copy.
    /// assert_eq!(unsafe { buffer.as_slice() }, &[1, 2, 3]);
    /// # Ok(()) }
    /// ```
    pub fn new_from_slice(env: JsEnv, values: &[T]) -> Result<Self, JsCallError> {
        let mut buffer = Self::new(env, values.len())?;
        // The new buffer is still private to Rust.
        unsafe { buffer.as_mut_slice() }.copy_from_slice(values);
        Ok(buffer)
    }

    /// Returns a handle to the JavaScript typed array for this buffer.
    ///
    /// Repeated calls return handles to the same array. No elements are
    /// copied. JavaScript can now modify or free the storage independently
    /// of the Rust handle.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer belongs to a different environment
    /// or the runtime cannot create the typed array.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv, buffer::JsValueBufferExt};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let mut buffer = JsBuffer::<u8>::new(env, 4)?;
    /// let array = buffer.as_value(env)?;
    /// assert!(array.as_buffer::<i8>().is_none());
    /// let other = array.into_buffer::<u8>().unwrap();
    /// assert_eq!(other.as_ptr(), buffer.as_ptr());
    /// drop(other);
    /// // SAFETY: Neither handle was shared and no borrows remain.
    /// unsafe { buffer.free()? };
    /// # Ok(()) }
    /// ```
    pub fn as_value(&mut self, env: JsEnv) -> Result<JsValue, JsCallError> {
        Ok(self.inner.as_js_handle(env.into())?.into())
    }

    /// Consumes the buffer and returns its JavaScript typed array.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`as_value`](Self::as_value).
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsCallError, JsEnv, JsValue, ToJsBuffer};
    /// fn bytes(env: JsEnv, data: Vec<u8>) -> Result<JsValue, JsCallError> {
    ///     data.try_to_js_buffer(env)?.into_value(env)
    /// }
    /// ```
    pub fn into_value(mut self, env: JsEnv) -> Result<JsValue, JsCallError> {
        self.as_value(env)
    }

    /// Returns the number of elements in the buffer.
    ///
    /// The length is recorded when the handle is created. It does not
    /// indicate whether the storage is still valid.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` if the buffer contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let buffer = JsBuffer::<u8>::new(env, 0)?;
    /// assert!(buffer.is_empty());
    /// assert_eq!(buffer.byte_len(), 0);
    /// # Ok(()) }
    /// ```
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Returns the length of the buffer in bytes, excluding spare capacity.
    pub fn byte_len(&self) -> usize {
        self.len() * std::mem::size_of::<T>()
    }

    /// Returns a raw pointer to the buffer's elements.
    ///
    /// The pointer does not keep the storage alive. It must not be
    /// dereferenced if the buffer is empty, freed or detached. For the
    /// requirements on reading the elements, see [`as_slice`](Self::as_slice).
    pub fn as_ptr(&self) -> *const T {
        self.inner.ptr().cast()
    }

    /// Returns a mutable raw pointer to the buffer's elements.
    ///
    /// The pointer has the same lifetime restrictions as the pointer
    /// returned by [`as_ptr`](Self::as_ptr). Borrowing this handle mutably
    /// does not exclude access from JavaScript or another Rust handle.
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.inner.mut_ptr().cast()
    }

    /// Returns a shared slice of the buffer's elements.
    ///
    /// # Safety
    ///
    /// The allocation must remain live, attached and valid for reads for
    /// the lifetime of the slice. No code, including JavaScript or code
    /// using another handle, may modify the elements during that time.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let buffer = JsBuffer::new_from_slice(env, &[1_u8, 2, 3])?;
    /// // SAFETY: Only this handle has access to the new allocation.
    /// assert_eq!(unsafe { buffer.as_slice() }, &[1, 2, 3]);
    /// # Ok(()) }
    /// ```
    pub unsafe fn as_slice(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.as_ptr(), self.len()) }
    }

    /// Returns a mutable slice of the buffer's elements.
    ///
    /// # Safety
    ///
    /// The allocation must remain live, attached and valid for reads and
    /// writes for the lifetime of the slice. All accesses to the elements
    /// during that time must go through the returned slice or pointers and
    /// references derived from it. This excludes even reads from JavaScript.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let mut buffer = JsBuffer::<u8>::new(env, 4)?;
    /// // SAFETY: This is the only handle and the buffer has not been exposed.
    /// let bytes = unsafe { buffer.as_mut_slice() };
    /// bytes[1..3].fill(5);
    /// assert_eq!(bytes, &[0, 5, 5, 0]);
    /// # Ok(()) }
    /// ```
    pub unsafe fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.as_mut_ptr(), self.len()) }
    }

    /// Releases the storage shared by this buffer and its JavaScript array.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime fails to detach the backing buffer.
    ///
    /// # Safety
    ///
    /// All borrows of the storage must have ended. Neither Rust nor
    /// JavaScript may access the storage again, including through pointers,
    /// other buffer handles or subarrays.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsCallError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let mut buffer = JsBuffer::<u8>::new(env, 8)?;
    /// let array = buffer.as_value(env)?;
    /// drop(array);
    /// // SAFETY: The array was never passed on and no borrows remain.
    /// unsafe { buffer.free()? };
    /// # Ok(()) }
    /// ```
    pub unsafe fn free(self) -> Result<(), JsCallError> {
        Ok(unsafe { self.inner.free()? })
    }
}

/// A conversion into a [`JsBuffer`].
///
/// Vectors and boxed slices transfer their allocations without copying
/// elements. An array is moved into a boxed slice first. A borrowed slice
/// is copied into a new boxed slice, leaving the original storage intact.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsCallError, JsEnv, ToJsBuffer};
/// # fn example(env: JsEnv) -> Result<(), JsCallError> {
/// let bytes = vec![1_u8, 2, 3];
/// let ptr = bytes.as_ptr();
/// let buffer = bytes.try_to_js_buffer(env)?;
/// assert_eq!(buffer.as_ptr(), ptr);
///
/// let pair = [10_i32, 20].to_js_buffer(env);
/// assert_eq!(pair.len(), 2);
/// # Ok(()) }
/// ```
pub trait ToJsBuffer<T: JsBufferElement>: Sized {
    /// Attempts to transfer the elements of `self` into a buffer in `env`.
    ///
    /// # Errors
    ///
    /// Returns an error if [`JsBuffer::from_allocation`] cannot create the
    /// buffer. The original collection is consumed even on error.
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsCallError>;

    /// Transfers the elements of `self` into a buffer in `env`.
    ///
    /// # Panics
    ///
    /// Panics if [`try_to_js_buffer`](Self::try_to_js_buffer) returns an error.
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

impl<T: JsBufferElement> TryFrom<JsValue> for JsBuffer<T> {
    type Error = JsCallError;

    fn try_from(value: JsValue) -> Result<Self, JsCallError> {
        let handle = buffer_imp::JsBuffer::from_js_handle(value.into())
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

/// Methods for recovering a [`JsBuffer`] from a [`JsValue`].
///
/// Both methods share the existing storage. Use [`JsBuffer::try_from`] to
/// obtain an error instead of `None`.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsValue, buffer::JsValueBufferExt};
///
/// fn sample_count(value: &JsValue) -> Option<usize> {
///     Some(value.as_buffer::<f32>()?.len())
/// }
/// ```
pub trait JsValueBufferExt {
    /// Returns another handle to the buffer, or `None` if this value is
    /// not a live Rustier buffer with elements of type `T`.
    fn as_buffer<T: JsBufferElement>(&self) -> Option<JsBuffer<T>>;

    /// Consumes the value, returning its buffer if it is a live Rustier
    /// buffer with elements of type `T`, or `None` otherwise.
    fn into_buffer<T: JsBufferElement>(self) -> Option<JsBuffer<T>>;
}

impl JsValueBufferExt for JsValue {
    fn as_buffer<T: JsBufferElement>(&self) -> Option<JsBuffer<T>> {
        self.clone().into_buffer()
    }

    fn into_buffer<T: JsBufferElement>(self) -> Option<JsBuffer<T>> {
        self.try_into().ok()
    }
}
