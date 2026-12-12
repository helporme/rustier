//! Low-level handles for WebAssembly environments and JavaScript values.

use std::{alloc::Layout, marker::PhantomData, ptr::NonNull, rc::Rc};

use super::{BufferData, JsBufferKind, JsHandleError, JsValueType};
use crate::{Allocation, JsBufferElement, allocation::Storage};

// This import-module name must match the key generated in rustier_compiler's codegen/transport/wasm.rs.
#[link(wasm_import_module = "./rustier-wasm-rt.mjs")]
unsafe extern "C" {
    fn __rustier_js_set_error(ptr: *const u8, len: usize);
    fn __rustier_js_new_number(value: f64) -> u32;
    fn __rustier_js_new_i64(value: i64) -> u32;
    fn __rustier_js_new_u64(value: u64) -> u32;
    fn __rustier_js_i64(handle: u32, invalid: *mut u8) -> i64;
    fn __rustier_js_u64(handle: u32, invalid: *mut u8) -> u64;
    fn __rustier_js_new_i128(low: u64, high: i64) -> u32;
    fn __rustier_js_new_u128(low: u64, high: u64) -> u32;
    fn __rustier_js_bigint_two_words(handle: u32, words: *mut [u64; 2]) -> i32;
    fn __rustier_js_new_string(ptr: *const u8, len: usize) -> u32;
    fn __rustier_js_new_boolean(value: bool) -> u32;
    fn __rustier_js_new_symbol(ptr: *const u8, len: usize, has_description: bool) -> u32;
    fn __rustier_js_null() -> u32;
    fn __rustier_js_undefined() -> u32;
    fn __rustier_js_new_object() -> u32;
    fn __rustier_js_type_of(handle: u32) -> JsValueType;
    fn __rustier_js_number(handle: u32) -> f64;
    fn __rustier_js_boolean(handle: u32) -> bool;
    fn __rustier_js_string_encode(handle: u32) -> u32;
    fn __rustier_js_buffer_length(handle: u32) -> f64;
    fn __rustier_js_buffer_copy(handle: u32, ptr: *mut u8, len: usize);
    fn __rustier_js_read_buffer(handle: u32, fields: *mut [u64; 3]) -> bool;
    fn __rustier_js_attach_buffer(
        kind: u32,
        len: usize,
        address: usize,
        capacity_bytes: usize,
        align: u32,
        failed: *mut u32,
    ) -> u32;
    fn __rustier_js_free_buffer(handle: u32);
    fn __rustier_js_exception_message(handle: u32) -> u32;
    fn __rustier_js_clone_ref(handle: u32) -> u32;
    fn __rustier_js_drop_ref(handle: u32);
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct JsEnvHandle(PhantomData<Rc<()>>);

impl JsEnvHandle {
    /// # Safety
    ///
    /// `raw` must be zero and used on the owning JavaScript thread.
    pub unsafe fn from_raw(_raw: usize) -> Self {
        Self(PhantomData)
    }

    pub fn into_raw(self) -> usize {
        0
    }

    pub fn set_error(&self, error: super::TransportError) {
        let message = error.as_ref();

        unsafe { __rustier_js_set_error(message.as_ptr(), message.len()) };
    }
}

#[derive(Debug)]
pub struct JsValueHandle(u32, PhantomData<Rc<()>>);

impl JsValueHandle {
    pub(crate) fn number(_env: JsEnvHandle, value: f64) -> Self {
        Self(unsafe { __rustier_js_new_number(value) }, PhantomData)
    }

    pub(crate) fn i64(_env: JsEnvHandle, value: i64) -> Self {
        Self(unsafe { __rustier_js_new_i64(value) }, PhantomData)
    }

    pub(crate) fn u64(_env: JsEnvHandle, value: u64) -> Self {
        Self(unsafe { __rustier_js_new_u64(value) }, PhantomData)
    }

    pub fn i128(_env: JsEnvHandle, value: i128) -> Self {
        let raw = unsafe { __rustier_js_new_i128(value as u64, (value >> 64) as i64) };
        Self(raw, PhantomData)
    }

    pub fn u128(_env: JsEnvHandle, value: u128) -> Self {
        let raw = unsafe { __rustier_js_new_u128(value as u64, (value >> 64) as u64) };
        Self(raw, PhantomData)
    }

    pub fn string(_env: JsEnvHandle, value: &str) -> Self {
        Self(
            unsafe { __rustier_js_new_string(value.as_ptr(), value.len()) },
            PhantomData,
        )
    }

    pub(crate) fn boolean(_env: JsEnvHandle, value: bool) -> Self {
        Self(unsafe { __rustier_js_new_boolean(value) }, PhantomData)
    }

    pub(crate) fn symbol(_env: JsEnvHandle, description: Option<&str>) -> Self {
        let text = description.unwrap_or_default();
        Self(
            unsafe { __rustier_js_new_symbol(text.as_ptr(), text.len(), description.is_some()) },
            PhantomData,
        )
    }

    pub(crate) fn null(_env: JsEnvHandle) -> Self {
        Self(unsafe { __rustier_js_null() }, PhantomData)
    }

    pub(crate) fn undefined(_env: JsEnvHandle) -> Self {
        Self(unsafe { __rustier_js_undefined() }, PhantomData)
    }

    pub(crate) fn object(_env: JsEnvHandle) -> Self {
        Self(unsafe { __rustier_js_new_object() }, PhantomData)
    }
}

#[derive(Debug)]
pub struct JsBufferHandle {
    data: BufferData,
    state: BufferState,
}

#[derive(Debug)]
enum BufferState {
    Owned(Storage),
    Exposed(JsValueHandle),
}

impl JsBufferHandle {
    pub fn new(_env: JsEnvHandle, kind: JsBufferKind, len: usize) -> Result<Self, JsHandleError> {
        let bytes = kind.byte_len(len)?;
        let layout = Layout::from_size_align(bytes, kind.item_size())
            .map_err(|_| JsHandleError::Message("buffer too long"))?;
        let storage =
            Storage::zeroed(layout).ok_or(JsHandleError::Message("could not allocate buffer"))?;
        Self::with_storage(kind, bytes, storage)
    }

    pub(crate) fn from_allocation<T: JsBufferElement>(
        _env: JsEnvHandle,
        allocation: Allocation<T>,
    ) -> Result<Self, JsHandleError> {
        Self::with_storage(T::KIND, size_of_val(&*allocation), allocation.storage)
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

    pub fn from_js_handle(value: JsValueHandle) -> Option<Self> {
        let mut fields = [0u64; 3];
        if !unsafe { __rustier_js_read_buffer(value.0, &mut fields) } {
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

    pub fn as_js_handle(&mut self, _env: JsEnvHandle) -> Result<JsValueHandle, JsHandleError> {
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
        let value = JsValueHandle(raw, PhantomData);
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
            unsafe { __rustier_js_free_buffer(value.0) };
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

impl JsValueHandle {
    /// Borrows the value's slot in this Wasm instance without transferring it
    /// to JavaScript. The handle must stay alive while the slot is in use.
    pub fn as_raw(&self) -> u32 {
        self.0
    }

    pub fn env(&self) -> JsEnvHandle {
        JsEnvHandle(PhantomData)
    }

    pub fn type_of(&self) -> JsValueType {
        unsafe { __rustier_js_type_of(self.0) }
    }

    pub fn as_f64(&self) -> Option<f64> {
        (self.type_of() == JsValueType::Number).then(|| unsafe { __rustier_js_number(self.0) })
    }

    pub(crate) fn as_i64(&self) -> Option<i64> {
        let mut invalid = 0;
        let value = unsafe { __rustier_js_i64(self.0, &mut invalid) };
        (invalid == 0).then_some(value)
    }

    pub(crate) fn as_u64(&self) -> Option<u64> {
        let mut invalid = 0;
        let value = unsafe { __rustier_js_u64(self.0, &mut invalid) };
        (invalid == 0).then_some(value)
    }

    pub(super) fn bigint_parts(&self) -> Option<(bool, u128)> {
        let mut words = [0u64; 2];
        let sign = unsafe { __rustier_js_bigint_two_words(self.0, &mut words) };
        (sign >= 0).then(|| {
            (
                sign != 0,
                (u128::from(words[1]) << 64) | u128::from(words[0]),
            )
        })
    }

    pub fn as_bool(&self) -> Option<bool> {
        (self.type_of() == JsValueType::Boolean).then(|| unsafe { __rustier_js_boolean(self.0) })
    }

    pub fn to_string(&self) -> Option<String> {
        if self.type_of() != JsValueType::String {
            return None;
        }

        let encoded = Self(unsafe { __rustier_js_string_encode(self.0) }, PhantomData);
        let length = unsafe { __rustier_js_buffer_length(encoded.0) } as usize;
        let mut bytes = vec![0; length];

        unsafe {
            __rustier_js_buffer_copy(encoded.0, bytes.as_mut_ptr(), bytes.len());
        }

        drop(encoded);

        Some(String::from_utf8(bytes).expect("JavaScript encoder returned invalid UTF-8"))
    }

    pub(crate) fn exception_message(&self) -> Option<String> {
        Self(
            unsafe { __rustier_js_exception_message(self.0) },
            PhantomData,
        )
        .to_string()
    }

    pub fn into_raw(self) -> u32 {
        let raw = self.0;

        std::mem::forget(self);

        raw
    }

    /// # Safety
    ///
    /// `raw` must be a live handle transferred by [`Self::into_raw`] in this
    /// Wasm instance. Each transferred owner may be reconstructed only once,
    /// on the owning JavaScript thread.
    pub unsafe fn from_raw(raw: u32) -> Self {
        Self(raw, PhantomData)
    }

    /// # Safety
    ///
    /// `raw` must refer to a live value in this Wasm instance for the duration
    /// of the call. The call must be made on its owning JavaScript thread.
    pub unsafe fn clone_from_raw(raw: u32) -> Self {
        Self(unsafe { __rustier_js_clone_ref(raw) }, PhantomData)
    }
}

impl Clone for JsValueHandle {
    fn clone(&self) -> Self {
        Self(unsafe { __rustier_js_clone_ref(self.0) }, PhantomData)
    }
}

impl Drop for JsValueHandle {
    fn drop(&mut self) {
        unsafe {
            __rustier_js_drop_ref(self.0);
        }
    }
}
