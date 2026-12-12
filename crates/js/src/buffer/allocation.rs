use super::JsBufferElement;
use crate::JsCallError;
use std::ops::{Deref, DerefMut};

/// Owned storage for the elements of a [`JsBuffer`](super::JsBuffer).
///
/// An `Allocation<T>` dereferences to a slice of its initialized elements.
/// Converting a vector to an allocation preserves its length and capacity.
/// Only the initialized elements are accessible through the slice.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::Allocation;
///
/// let mut storage = Allocation::from([1_u16, 2, 3]);
/// storage.reverse();
/// assert_eq!(&*storage, &[3, 2, 1]);
/// ```
#[derive(Debug)]
pub struct Allocation<T: JsBufferElement>(Vec<T>);

impl<T: JsBufferElement> Allocation<T> {
    /// Allocates space for `len` elements and initializes each to zero.
    ///
    /// # Errors
    ///
    /// Returns an error if the requested size exceeds [`isize::MAX`] bytes
    /// or the allocator cannot provide the requested storage.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Allocation;
    ///
    /// let storage = Allocation::<f32>::new(3).unwrap();
    /// assert_eq!(&*storage, &[0.0; 3]);
    /// ```
    pub fn new(len: usize) -> Result<Self, JsCallError> {
        std::alloc::Layout::array::<T>(len).map_err(|_| JsCallError::new("buffer too long"))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(len)
            .map_err(|_| JsCallError::new("could not allocate buffer"))?;
        values.resize(len, T::default());
        Ok(Self(values))
    }

    /// Creates an allocation from a pointer, a length and a capacity.
    ///
    /// Both `len` and `capacity` are measured in elements, not bytes.
    /// Ownership of the storage passes to the returned allocation.
    ///
    /// # Safety
    ///
    /// The arguments must satisfy all the requirements of
    /// [`Vec::from_raw_parts`]. In particular:
    ///
    /// * `ptr` must be non-null and aligned for `T`, even if `capacity` is zero.
    /// * For nonzero `capacity`, `ptr` must denote a live allocation from
    ///   the global allocator with the exact layout of `capacity` elements
    ///   of `T`. Its size must not exceed [`isize::MAX`] bytes.
    /// * `len` must not exceed `capacity`, and the first `len` elements
    ///   must be initialized.
    /// * The previous owner must not access or free the storage afterward.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Allocation;
    ///
    /// let (ptr, len, cap) = vec![1_u8, 2, 3].into_raw_parts();
    /// // SAFETY: These are the unmodified parts of the same vector.
    /// let storage = unsafe { Allocation::from_raw_parts(ptr, len, cap) };
    /// assert_eq!(&*storage, &[1, 2, 3]);
    /// ```
    pub unsafe fn from_raw_parts(ptr: *mut T, len: usize, capacity: usize) -> Self {
        Self(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
    }

    /// Returns the number of elements for which storage has been allocated.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Allocation;
    ///
    /// let storage = Allocation::from(Vec::<u8>::with_capacity(10));
    /// assert!(storage.capacity() >= 10);
    /// assert!(storage.is_empty());
    /// ```
    pub fn capacity(&self) -> usize {
        self.0.capacity()
    }

    /// Converts the allocation into a vector without copying its elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::Allocation;
    ///
    /// let storage = Allocation::from(vec![1_u8, 2]);
    /// let ptr = storage.as_ptr();
    /// let v = storage.into_vec();
    /// assert_eq!(v.as_ptr(), ptr);
    /// ```
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

impl<T: JsBufferElement> Deref for Allocation<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<T: JsBufferElement> DerefMut for Allocation<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<T: JsBufferElement> AsRef<[T]> for Allocation<T> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}

impl<T: JsBufferElement> From<Vec<T>> for Allocation<T> {
    fn from(values: Vec<T>) -> Self {
        Self(values)
    }
}

impl<T: JsBufferElement> From<Box<[T]>> for Allocation<T> {
    fn from(values: Box<[T]>) -> Self {
        Self(values.into_vec())
    }
}

impl<T: JsBufferElement, const N: usize> From<[T; N]> for Allocation<T> {
    fn from(values: [T; N]) -> Self {
        Box::<[T]>::from(values).into()
    }
}
