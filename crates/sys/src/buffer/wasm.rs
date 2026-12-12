use super::{BufferData, Storage};
use crate::{JsBufferElement, JsBufferKind, JsEnv, JsHandleError, JsValue, abi::*};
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
    pub fn new(_env: JsEnv, kind: JsBufferKind, len: usize) -> Result<Self, JsHandleError> {
        let bytes = kind.byte_len(len)?;
        let layout = Layout::from_size_align(bytes, kind.item_size())
            .map_err(|_| JsHandleError::Message("buffer too long"))?;
        let storage =
            Storage::zeroed(layout).ok_or(JsHandleError::Message("could not allocate buffer"))?;
        Self::with_storage(kind, bytes, storage)
    }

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

    pub fn from_js_handle(value: JsValue) -> Option<Self> {
        let mut fields = [0u64; 3];
        if !unsafe { __rustier_js_read_buffer(value.as_raw(), &mut fields) } {
            return None;
        }

        let [address, byte_len, kind] = fields;
        let kind = JsBufferKind::from_raw(u32::try_from(kind).ok()?)?;
        let data = std::ptr::with_exposed_provenance_mut(usize::try_from(address).ok()?);
        let data = BufferData::new(data, usize::try_from(byte_len).ok()?, kind)?;
        Some(Self {
            data,
            state: BufferState::Exposed(value),
        })
    }

    pub fn kind(&self) -> JsBufferKind {
        self.data.kind
    }

    pub fn len(&self) -> usize {
        self.data.byte_len / self.data.kind.item_size()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn ptr(&self) -> *const u8 {
        self.data.data.as_ptr()
    }

    pub fn mut_ptr(&mut self) -> *mut u8 {
        self.data.data.as_ptr()
    }

    pub fn as_js_handle(&mut self, _env: JsEnv) -> Result<JsValue, JsHandleError> {
        let storage = match &self.state {
            BufferState::Owned(storage) => storage,
            BufferState::Exposed(value) => return Ok(value.clone()),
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
        let previous = std::mem::replace(&mut self.state, BufferState::Exposed(value.clone()));
        std::mem::forget(previous);
        Ok(value)
    }

    /// # Safety
    /// No Rust or JavaScript view of this storage may be used afterward.
    pub unsafe fn free(self) -> Result<(), JsHandleError> {
        if let BufferState::Exposed(value) = &self.state {
            unsafe { __rustier_js_free_buffer(value.as_raw()) };
        }
        Ok(())
    }
}

#[doc(hidden)]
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

/// # Safety
/// `data` must be a live global allocation with the exact given size and alignment.
#[doc(hidden)]
pub unsafe fn free_buffer_bytes(data: *mut u8, capacity_bytes: usize, align: u32) {
    drop(Storage {
        ptr: unsafe { NonNull::new_unchecked(data) },
        layout: unsafe { Layout::from_size_align_unchecked(capacity_bytes, align as usize) },
    });
}
