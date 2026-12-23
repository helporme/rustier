use super::{BufferData, Storage};
use crate::{JsBufferElement, JsBufferKind, JsEnv, JsHandleError, JsValue, imports::*};
use std::{
    alloc::{Layout, alloc_zeroed},
    ptr::NonNull,
};

impl Storage {
    fn zeroed(layout: Layout) -> Option<Self> {
        let ptr = if layout.size() == 0 {
            layout.dangling_ptr()
        } else {
            NonNull::new(unsafe { alloc_zeroed(layout) })?
        };
        Some(Self { ptr, layout })
    }
}

/// A region of WebAssembly linear memory that can back a typed array.
///
/// Until the first successful call to [`as_js_handle`](Self::as_js_handle),
/// dropping a newly created buffer releases its storage. Once exposed, the
/// allocation is registered with JavaScript and must be freed explicitly.
#[derive(Debug)]
pub struct JsBuffer {
    data: BufferData,
    state: BufferState,
}

#[derive(Debug)]
enum BufferState {
    Owned(Storage),
    Exposed(JsValue),
}

impl JsBuffer {
    /// Allocates `len` zeroed elements of the given kind in linear memory.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout is invalid or the allocation fails.
    pub fn new(_env: JsEnv, kind: JsBufferKind, len: usize) -> Result<Self, JsHandleError> {
        let bytes = kind.byte_len(len)?;
        let layout = Layout::from_size_align(bytes, kind.item_size())
            .map_err(|_| JsHandleError::Message("buffer too long"))?;
        let storage =
            Storage::zeroed(layout).ok_or(JsHandleError::Message("could not allocate buffer"))?;
        Self::with_storage(kind, bytes, storage)
    }

    /// Takes ownership of a vector's storage without copying its elements.
    ///
    /// The buffer retains the allocation's full capacity for deallocation
    /// but exposes only the initialized elements.
    ///
    /// # Errors
    ///
    /// Returns an error if the storage is not aligned for the element kind.
    pub fn from_vec<T: JsBufferElement>(
        _env: JsEnv,
        values: Vec<T>,
    ) -> Result<Self, JsHandleError> {
        Self::with_storage(T::KIND, size_of_val(&*values), Storage::from_vec(values))
    }

    fn with_storage(
        kind: JsBufferKind,
        bytes: usize,
        storage: Storage,
    ) -> Result<Self, JsHandleError> {
        let data = BufferData::new(storage.ptr.as_ptr(), bytes, kind)
            .ok_or(JsHandleError::Message("invalid buffer pointer"))?;
        Ok(Self {
            data,
            state: BufferState::Owned(storage),
        })
    }

    /// Returns a handle to the same allocation if `value` is a buffer
    /// registered with this instance, or `None` otherwise.
    pub fn from_js_handle(value: JsValue) -> Option<Self> {
        let mut fields = [0usize; 2];
        let kind = JsBufferKind::from_raw(unsafe {
            __rustier_js_read_buffer(value.as_raw(), &mut fields)
        })?;
        let [address, byte_len] = fields;
        let data = std::ptr::with_exposed_provenance_mut(address);
        let data = BufferData::new(data, byte_len, kind)?;
        Some(Self {
            data,
            state: BufferState::Exposed(value),
        })
    }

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
    /// Do not dereference it if the buffer is empty or freed. A read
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

    /// Returns a JavaScript typed array over the buffer's storage.
    ///
    /// The first successful call registers the allocation with JavaScript.
    /// Later calls return handles to the same array.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime cannot create the view. In that
    /// case the buffer retains ownership of its storage.
    pub fn as_js_handle(&mut self, _env: JsEnv) -> Result<JsValue, JsHandleError> {
        self.expose()?;
        let BufferState::Exposed(value) = &self.state else {
            unreachable!()
        };
        Ok(value.clone())
    }

    /// Consumes the buffer and returns its typed array without copying.
    /// JavaScript must release the allocation when it is no longer in use.
    ///
    /// # Errors
    ///
    /// Returns an error if JavaScript cannot create the view.
    pub fn into_js_handle(mut self, _env: JsEnv) -> Result<JsValue, JsHandleError> {
        self.expose()?;
        let BufferState::Exposed(value) = self.state else {
            unreachable!()
        };
        Ok(value)
    }

    fn expose(&mut self) -> Result<(), JsHandleError> {
        let BufferState::Owned(storage) = &self.state else {
            return Ok(());
        };
        let mut failed = 0;
        let raw = unsafe {
            __rustier_js_attach_buffer(
                self.kind() as u32,
                self.len(),
                storage.ptr.as_ptr().expose_provenance(),
                storage.layout.size(),
                storage.layout.align() as u32,
                &mut failed,
            )
        };
        let value = unsafe { JsValue::from_raw(raw) };
        if failed != 0 {
            return Err(value.into());
        }

        // The registry now holds the allocation layout until either side calls free.
        let previous = std::mem::replace(&mut self.state, BufferState::Exposed(value));
        std::mem::forget(previous);
        Ok(())
    }

    /// Releases the allocation, removing it from the registry if necessary.
    ///
    /// This does not detach the typed array. Its bytes may immediately be
    /// reused by the allocator.
    ///
    /// # Safety
    ///
    /// All borrows of the storage must have ended. No Rust or JavaScript
    /// code may access the bytes again, including through subarrays or
    /// previously obtained pointers.
    pub unsafe fn free(self) -> Result<(), JsHandleError> {
        if let BufferState::Exposed(value) = &self.state {
            unsafe { __rustier_js_free_buffer(value.as_raw()) };
        }
        Ok(())
    }
}

/// Allocates `len` zeroed bytes with alignment `align`, returning a null
/// pointer if the layout is invalid or the allocation fails.
pub fn allocate_buffer_bytes(len: usize, align: u32) -> *mut u8 {
    let Some(storage) = Layout::from_size_align(len, align as usize)
        .ok()
        .and_then(Storage::zeroed)
    else {
        return std::ptr::null_mut();
    };
    let ptr = storage.ptr.as_ptr();
    std::mem::forget(storage);
    ptr
}

/// Releases the storage of a registered WebAssembly buffer.
///
/// # Safety
///
/// `data` must be non-null and aligned to `align`. For nonzero
/// `capacity_bytes` it must point to a live global allocation with exactly
/// that size and alignment. The layout must be valid even for zero bytes.
/// All borrows must have ended and the caller must relinquish all access
/// to the allocation, including from JavaScript.
pub unsafe fn free_buffer_bytes(data: *mut u8, capacity_bytes: usize, align: u32) {
    drop(Storage {
        ptr: unsafe { NonNull::new_unchecked(data) },
        layout: unsafe { Layout::from_size_align_unchecked(capacity_bytes, align as usize) },
    });
}
