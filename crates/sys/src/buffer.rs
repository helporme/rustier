//! Storage shared with JavaScript typed arrays.
//!
//! [`JsBuffer`] records its element type as a [`JsBufferKind`] at run
//! time. Its length is measured in elements, but its pointers address
//! bytes. Check the kind before interpreting those bytes as Rust values.
//!
//! ```
//! use rustier_sys::JsBuffer;
//!
//! fn byte_len(buffer: &JsBuffer) -> usize {
//!     buffer.len() * buffer.kind().item_size()
//! }
//! ```

mod element;
#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

use super::js::JsHandleError;
pub use element::{JsBufferElement, JsBufferKind};
use std::alloc::{Layout, dealloc};
use std::ptr::NonNull;

#[cfg(not(target_family = "wasm"))]
pub use node::JsBuffer;
#[cfg(target_family = "wasm")]
pub use wasm::{JsBuffer, allocate_buffer_bytes, free_buffer_bytes};

impl JsBuffer {
    /// Returns the element type of the array.
    pub fn kind(&self) -> JsBufferKind {
        self.data.kind
    }

    /// Returns the original length in elements, not bytes.
    pub fn len(&self) -> usize {
        self.data.byte_len / self.data.kind.item_size()
    }

    /// Returns `true` if the original length is zero.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a pointer to the start of the storage.
    ///
    /// Do not dereference it if the buffer is empty, detached or freed. A read
    /// must not conflict with a write through another view.
    pub fn ptr(&self) -> *const u8 {
        self.data.data.as_ptr()
    }

    /// Returns a mutable pointer to the start of the storage.
    ///
    /// The restrictions on [`ptr`](Self::ptr) also apply here. A write
    /// requires exclusive access to the affected bytes.
    pub fn mut_ptr(&mut self) -> *mut u8 {
        self.data.data.as_ptr()
    }
}

/// Owns the storage of a numeric vector until a call finishes.
///
/// Dropping this value releases the allocation, including any spare capacity.
#[derive(Debug)]
pub struct Storage {
    ptr: NonNull<u8>,
    layout: Layout,
}

impl Storage {
    /// Takes ownership of the vector's allocation without copying its elements.
    pub fn from_vec<T: JsBufferElement>(values: Vec<T>) -> Self {
        let layout = Layout::array::<T>(values.capacity()).unwrap();
        let (ptr, _, _) = values.into_raw_parts();
        Self {
            ptr: NonNull::new(ptr.cast()).unwrap(),
            layout,
        }
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            unsafe { dealloc(self.ptr.as_ptr(), self.layout) };
        }
    }
}

impl JsBufferKind {
    fn byte_len(self, len: usize) -> Result<usize, JsHandleError> {
        len.checked_mul(self.item_size())
            .filter(|&bytes| bytes <= isize::MAX as usize)
            .ok_or(JsHandleError::Message("buffer too long"))
    }
}

#[derive(Clone, Copy, Debug)]
struct BufferData {
    data: NonNull<u8>,
    byte_len: usize,
    kind: JsBufferKind,
}

impl BufferData {
    fn new(data: *mut u8, byte_len: usize, kind: JsBufferKind) -> Option<Self> {
        if byte_len > isize::MAX as usize {
            return None;
        }
        let data = if byte_len == 0 {
            NonNull::<u64>::dangling().cast()
        } else if data.addr() % kind.item_size() == 0 {
            NonNull::new(data)?
        } else {
            return None;
        };

        Some(Self {
            data,
            byte_len,
            kind,
        })
    }
}
