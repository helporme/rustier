use super::JsBufferElement;
use crate::JsCallError;
use std::ops::{Deref, DerefMut};

/// An owned allocation with an initialized prefix of `len` numeric elements.
/// Only that prefix is exposed when ownership moves to a JavaScript buffer.
#[derive(Debug)]
pub struct Allocation<T: JsBufferElement>(Vec<T>);

impl<T: JsBufferElement> Allocation<T> {
    /// Allocates `len` zero-initialized elements.
    pub fn new(len: usize) -> Result<Self, JsCallError> {
        std::alloc::Layout::array::<T>(len).map_err(|_| JsCallError::new("buffer too long"))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(len)
            .map_err(|_| JsCallError::new("could not allocate buffer"))?;
        values.resize(len, T::default());
        Ok(Self(values))
    }

    /// Takes ownership of an allocation without copying its contents.
    ///
    /// # Safety
    /// The caller must meet the requirements of [`Vec::from_raw_parts`] and
    /// relinquish ownership of the storage. Both counts are in elements.
    pub unsafe fn from_raw_parts(ptr: *mut T, len: usize, capacity: usize) -> Self {
        Self(unsafe { Vec::from_raw_parts(ptr, len, capacity) })
    }

    pub fn capacity(&self) -> usize {
        self.0.capacity()
    }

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
