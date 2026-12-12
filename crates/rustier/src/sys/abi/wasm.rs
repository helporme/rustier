pub use crate::sys::buffer::{allocate_buffer_bytes, free_buffer_bytes};
use crate::{JsValueType, sys::js};

pub fn env() -> crate::JsEnv {
    crate::JsEnv {
        inner: js::JsEnv::current(),
    }
}

pub fn set_error(error: super::TransportError) {
    let message = error.as_ref();
    unsafe { __rustier_js_set_error(message.as_ptr(), message.len()) };
}

/// # Safety
/// `raw` must reference a live slot in this instance for the duration of the call.
pub unsafe fn clone_from_raw(raw: u32) -> crate::JsValue {
    crate::JsValue {
        inner: unsafe { js::JsValue::clone_from_raw(raw) },
    }
}

/// # Safety
/// `raw` must be an owned slot transferred to Rust exactly once.
pub unsafe fn from_raw(raw: u32) -> crate::JsValue {
    crate::JsValue {
        inner: unsafe { js::JsValue::from_raw(raw) },
    }
}

pub fn into_raw(value: crate::JsValue) -> u32 {
    value.inner.into_raw()
}

// This import-module name must match the key generated in rustier_compiler's codegen/transport/wasm.rs.
#[link(wasm_import_module = "./rustier-wasm-rt.mjs")]
unsafe extern "C" {
    pub(in crate::sys) fn __rustier_js_set_error(ptr: *const u8, len: usize);
    pub(in crate::sys) fn __rustier_js_new_number(value: f64) -> u32;
    pub(in crate::sys) fn __rustier_js_new_i64(value: i64) -> u32;
    pub(in crate::sys) fn __rustier_js_new_u64(value: u64) -> u32;
    pub(in crate::sys) fn __rustier_js_i64(handle: u32, invalid: *mut u8) -> i64;
    pub(in crate::sys) fn __rustier_js_u64(handle: u32, invalid: *mut u8) -> u64;
    pub(in crate::sys) fn __rustier_js_new_i128(low: u64, high: i64) -> u32;
    pub(in crate::sys) fn __rustier_js_new_u128(low: u64, high: u64) -> u32;
    pub(in crate::sys) fn __rustier_js_bigint_two_words(handle: u32, words: *mut [u64; 2]) -> i32;
    pub(in crate::sys) fn __rustier_js_new_string(ptr: *const u8, len: usize) -> u32;
    pub(in crate::sys) fn __rustier_js_new_boolean(value: bool) -> u32;
    pub(in crate::sys) fn __rustier_js_new_symbol(
        ptr: *const u8,
        len: usize,
        has_description: bool,
    ) -> u32;
    pub(in crate::sys) fn __rustier_js_null() -> u32;
    pub(in crate::sys) fn __rustier_js_undefined() -> u32;
    pub(in crate::sys) fn __rustier_js_new_object() -> u32;
    pub(in crate::sys) fn __rustier_js_type_of(handle: u32) -> JsValueType;
    pub(in crate::sys) fn __rustier_js_number(handle: u32) -> f64;
    pub(in crate::sys) fn __rustier_js_boolean(handle: u32) -> bool;
    pub(in crate::sys) fn __rustier_js_string_encode(handle: u32) -> u32;
    pub(in crate::sys) fn __rustier_js_buffer_length(handle: u32) -> f64;
    pub(in crate::sys) fn __rustier_js_buffer_copy(handle: u32, ptr: *mut u8, len: usize);
    pub(in crate::sys) fn __rustier_js_read_buffer(handle: u32, fields: *mut [u64; 3]) -> bool;
    pub(in crate::sys) fn __rustier_js_attach_buffer(
        kind: u32,
        len: usize,
        address: usize,
        capacity_bytes: usize,
        align: u32,
        failed: *mut u32,
    ) -> u32;
    pub(in crate::sys) fn __rustier_js_free_buffer(handle: u32);
    pub(in crate::sys) fn __rustier_js_exception_message(handle: u32) -> u32;
    pub(in crate::sys) fn __rustier_js_clone_ref(handle: u32) -> u32;
    pub(in crate::sys) fn __rustier_js_drop_ref(handle: u32);
}
