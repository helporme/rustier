use std::{
    alloc::{Layout, alloc_zeroed, dealloc},
    marker::PhantomData,
    ops::{Deref, DerefMut},
    ptr::NonNull,
    slice,
};

use super::JsBufferElement;
use crate::JsCallError;

/// An owned allocation with an initialized prefix of `len` numeric elements.
/// Only that prefix is exposed when ownership moves to a JavaScript buffer.
#[derive(Debug)]
pub struct Allocation<T: JsBufferElement> {
    pub(crate) storage: Storage,
    len: usize,
    marker: PhantomData<T>,
}

impl<T: JsBufferElement> Allocation<T> {
    /// Allocates `len` zero-initialized elements.
    pub fn new(len: usize) -> Result<Self, JsCallError> {
        let layout = Layout::array::<T>(len).map_err(|_| JsCallError::new("buffer too long"))?;
        let storage =
            Storage::zeroed(layout).ok_or_else(|| JsCallError::new("could not allocate buffer"))?;
        Ok(Self {
            storage,
            len,
            marker: PhantomData,
        })
    }

    /// Takes ownership of an allocation without copying its contents.
    ///
    /// # Safety
    /// `ptr` must be non-null and aligned for `T`. For nonzero `capacity`, it
    /// must be the start of a live allocation from Rust's global allocator
    /// with exactly `Layout::array::<T>(capacity)`. The first `len` elements
    /// must be initialized and `len <= capacity`. Both counts are in elements.
    /// The caller relinquishes ownership and must not use or free the storage.
    pub unsafe fn from_raw_parts(ptr: *mut T, len: usize, capacity: usize) -> Self {
        let layout = Layout::array::<T>(capacity).expect("invalid buffer capacity");
        assert!(len <= capacity, "buffer length exceeds capacity");
        Self {
            storage: Storage {
                ptr: NonNull::new(ptr.cast()).expect("null allocation pointer"),
                layout,
            },
            len,
            marker: PhantomData,
        }
    }

    pub fn capacity(&self) -> usize {
        self.storage.layout.size() / size_of::<T>()
    }
}

impl<T: JsBufferElement> Deref for Allocation<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        unsafe { slice::from_raw_parts(self.storage.ptr.as_ptr().cast(), self.len) }
    }
}

impl<T: JsBufferElement> DerefMut for Allocation<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { slice::from_raw_parts_mut(self.storage.ptr.as_ptr().cast(), self.len) }
    }
}

impl<T: JsBufferElement> From<Vec<T>> for Allocation<T> {
    fn from(values: Vec<T>) -> Self {
        let (ptr, len, capacity) = values.into_raw_parts();
        unsafe { Self::from_raw_parts(ptr, len, capacity) }
    }
}

impl<T: JsBufferElement> From<Box<[T]>> for Allocation<T> {
    fn from(values: Box<[T]>) -> Self {
        values.into_vec().into()
    }
}

/// The owner retained by the transport after the element type is erased.
#[derive(Debug)]
pub(crate) struct Storage {
    pub(crate) ptr: NonNull<u8>,
    pub(crate) layout: Layout,
}

impl Storage {
    pub(crate) fn zeroed(layout: Layout) -> Option<Self> {
        let ptr = if layout.size() == 0 {
            layout.dangling_ptr()
        } else {
            NonNull::new(unsafe { alloc_zeroed(layout) })?
        };
        Some(Self { ptr, layout })
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            unsafe { dealloc(self.ptr.as_ptr(), self.layout) };
        }
    }
}
