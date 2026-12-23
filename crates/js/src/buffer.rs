//! Zero-copy sharing of numeric data with JavaScript typed arrays.
//!
//! * To **share** storage with a typed array, create a [`JsBuffer`] or
//!   convert an existing collection with [`ToJsBuffer`].
//! * To **copy** numbers from part of an array or typed array, use
//!   [`read_array`]. To create an ordinary JavaScript array, use [`write_array`].
//! * To prepare storage in Rust before choosing a JavaScript environment,
//!   use [`Allocation`].

mod allocation;
mod array;

use crate::{
    Decoder, Encoder, Js, JsEnv, JsError, JsValue, convert::bridge::Argument, value::IntoValue,
};
pub use allocation::Allocation;
pub use array::{read_array, write_array};
use rustier_sys::buffer as buffer_imp;
pub use rustier_sys::{JsBufferElement, JsBufferKind, for_buffer_elements};
use std::marker::PhantomData;

/// A fixed-length buffer shared with a JavaScript typed array.
///
/// The [element type](JsBufferKind) determines the typed array. For example,
/// a `JsBuffer<i16>` appears as an `Int16Array`. Writes through either
/// handle are visible to both.
///
/// Use [`as_js`](Self::as_js) to obtain the array, or [`JsValue::from`] to
/// consume the Rust handle. In [`js!`](crate::js!), pass `@{&mut buffer}`
/// to keep the Rust handle. To recover a buffer, use [`JsBuffer::try_from`].
///
/// # Lifetime of the storage
///
/// Dropping the Rust handle does not invalidate an array held by JavaScript.
/// On Node.js, the backing storage can be garbage collected. On WebAssembly,
/// once the array is exposed, you must release its storage explicitly.
/// Call [`free`](Self::free) in Rust or `free(array)` from the `rustier`
/// JavaScript package only after both sides have finished using it.
///
/// JavaScript can free or detach the storage while Rust still has a handle.
/// This is why [`as_slice`](Self::as_slice) and
/// [`as_mut_slice`](Self::as_mut_slice) are unsafe.
///
/// # Examples
///
/// Prepare the elements in Rust and transfer them without copying.
/// The caller is responsible for releasing the returned array.
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsValue, ToJsBuffer};
///
/// fn squares(env: JsEnv) -> Result<JsValue, JsError> {
///     let values: Vec<u32> = (0..4).map(|i| i * i).collect();
///     JsValue::from(env, values.try_to_js_buffer(env)?)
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let buffer = JsBuffer::<u16>::new(env, 3)?;
    /// assert_eq!(buffer.len(), 3);
    /// assert_eq!(buffer.byte_len(), 6);
    /// # Ok(()) }
    /// ```
    pub fn new(env: JsEnv, len: usize) -> Result<Self, JsError> {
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let mut v = Vec::with_capacity(16);
    /// v.extend([1_u32, 2, 3]);
    /// let ptr = v.as_ptr();
    ///
    /// let buffer = JsBuffer::from_allocation(env, v.into())?;
    /// assert_eq!(buffer.as_ptr(), ptr);
    /// assert_eq!(buffer.len(), 3);
    /// # Ok(()) }
    /// ```
    pub fn from_allocation(env: JsEnv, allocation: Allocation<T>) -> Result<Self, JsError> {
        Ok(Self {
            inner: buffer_imp::JsBuffer::from_vec(env.into(), allocation.into_vec())?,
            marker: PhantomData,
        })
    }

    /// Creates a buffer by copying the elements of `values`.
    ///
    /// To transfer a vector without copying, use [`ToJsBuffer`] instead.
    ///
    /// # Errors
    ///
    /// Returns an error if [`new`](Self::new) cannot allocate the buffer.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let mut bytes = [1_u8, 2, 3];
    /// let buffer = JsBuffer::new_from_slice(env, &bytes)?;
    /// bytes.fill(0);
    /// // SAFETY: The buffer is private and owns a separate copy.
    /// assert_eq!(unsafe { buffer.as_slice() }, &[1, 2, 3]);
    /// # Ok(()) }
    /// ```
    pub fn new_from_slice(env: JsEnv, values: &[T]) -> Result<Self, JsError> {
        let mut buffer = Self::new(env, values.len())?;
        // The new buffer is still private to Rust.
        unsafe { buffer.as_mut_slice() }.copy_from_slice(values);
        Ok(buffer)
    }

    /// Returns a handle to the JavaScript typed array for this buffer.
    ///
    /// Repeated calls return handles to the same array without copying.
    /// See [`JsBuffer`] for when to release the storage.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer belongs to a different environment
    /// or the runtime cannot create the typed array.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let mut buffer = JsBuffer::<u8>::new(env, 4)?;
    /// let array = buffer.as_js(env)?;
    /// assert!(array.clone().to::<JsBuffer<i8>>().is_err());
    /// let other = array.to::<JsBuffer<u8>>()?;
    /// assert_eq!(other.as_ptr(), buffer.as_ptr());
    /// drop(other);
    /// // SAFETY: Only `buffer` remains and there are no outstanding borrows.
    /// unsafe { buffer.free()? };
    /// # Ok(()) }
    /// ```
    pub fn as_js(&mut self, env: JsEnv) -> Result<JsValue, JsError> {
        Ok(self.inner.as_js_handle(env.into())?.into())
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let buffer = JsBuffer::<u8>::new(env, 0)?;
    /// assert!(buffer.is_empty());
    /// assert_eq!(buffer.byte_len(), 0);
    /// # Ok(()) }
    /// ```
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Returns the original length in bytes, not elements.
    ///
    /// This is [`len`](Self::len) times the size of `T`.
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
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
    /// On Node.js this detaches the backing `ArrayBuffer`. On WebAssembly,
    /// JavaScript views may still appear usable after the memory is freed.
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
    /// # use rustier_js::{JsBuffer, JsError, JsEnv};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let mut buffer = JsBuffer::<u8>::new(env, 8)?;
    /// let array = buffer.as_js(env)?;
    /// drop(array);
    /// // SAFETY: The array was never passed on and no borrows remain.
    /// unsafe { buffer.free()? };
    /// # Ok(()) }
    /// ```
    pub unsafe fn free(self) -> Result<(), JsError> {
        unsafe { self.inner.free()? };
        Ok(())
    }
}

/// Converts a collection into a [`JsBuffer`].
///
/// Vectors and boxed slices transfer their allocations without copying
/// elements. Arrays and borrowed slices use a new allocation.
/// Prefer [`try_to_js_buffer`](Self::try_to_js_buffer) when the host may
/// reject the allocation.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsError, JsEnv, ToJsBuffer};
/// # fn example(env: JsEnv) -> Result<(), JsError> {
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
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsError>;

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
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsError> {
        JsBuffer::from_allocation(env, self.into())
    }
}

impl<T: JsBufferElement> ToJsBuffer<T> for Box<[T]> {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsError> {
        JsBuffer::from_allocation(env, self.into())
    }
}

impl<T: JsBufferElement, const N: usize> ToJsBuffer<T> for [T; N] {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsError> {
        Box::<[T]>::from(self).try_to_js_buffer(env)
    }
}

impl<T: JsBufferElement> ToJsBuffer<T> for &[T] {
    fn try_to_js_buffer(self, env: JsEnv) -> Result<JsBuffer<T>, JsError> {
        Box::<[T]>::from(self).try_to_js_buffer(env)
    }
}

impl<T: JsBufferElement> IntoValue for JsBuffer<T> {
    fn into_value(self, env: JsEnv) -> Result<JsValue, JsError> {
        Ok(self.inner.into_js_handle(env.into())?.into())
    }
}

unsafe impl<T: JsBufferElement> Js for JsBuffer<T> {
    type Repr = crate::repr::Handle;

    fn encode(self, out: &mut Encoder) -> Result<(), JsError> {
        out.value(self.into_value(out.env)?)
    }

    fn decode(input: &mut Decoder) -> Result<Self, JsError> {
        JsValue::decode(input)?.try_into()
    }
}

impl<T: JsBufferElement> Argument for &mut JsBuffer<T> {
    type Repr = crate::repr::Handle;
    fn size(&self) -> Result<usize, JsError> {
        Ok(4)
    }
    fn write(self, out: &mut Encoder) -> Result<(), JsError> {
        out.value(self.as_js(out.env)?)
    }
}

impl<T: JsBufferElement> TryFrom<JsValue> for JsBuffer<T> {
    type Error = JsError;

    /// Recovers a buffer without copying the elements.
    ///
    /// # Errors
    ///
    /// Returns an error unless `value` is a live Rustier typed array of
    /// the kind corresponding to `T`. For an ordinary typed array created
    /// in JavaScript, use [`read_array`] to copy the elements instead.
    fn try_from(value: JsValue) -> Result<Self, JsError> {
        let handle = buffer_imp::JsBuffer::from_js_handle(value.into())
            .filter(|handle| handle.kind() == T::KIND)
            .ok_or_else(|| JsError::new("expected a live Rustier buffer of the requested kind"))?;
        Ok(Self {
            inner: handle,
            marker: PhantomData,
        })
    }
}
