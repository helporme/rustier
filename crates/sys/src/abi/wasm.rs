pub use crate::buffer::{allocate_buffer_bytes, free_buffer_bytes};
use crate::{JsEnv, JsValue, JsValueType};

/// Returns the JavaScript environment of the current WebAssembly instance.
pub fn env() -> JsEnv {
    JsEnv::current()
}

/// Stores a `RustError` for JavaScript to throw after the call returns.
///
/// This replaces any pending error and does not interrupt Rust execution.
pub fn set_error(error: super::TransportError) {
    let message = error.as_ref();
    unsafe { __rustier_js_set_error(message.as_ptr(), message.len()) };
}

/// Creates an owned handle to the value in a borrowed table slot.
///
/// The original slot remains the responsibility of its owner.
///
/// # Safety
///
/// `raw` must identify a live slot in this instance for the duration of
/// the call. The caller must be on the instance's owning thread.
pub unsafe fn clone_from_raw(raw: u32) -> JsValue {
    unsafe { JsValue::clone_from_raw(raw) }
}

/// Takes ownership of a JavaScript value table slot.
///
/// # Safety
///
/// `raw` must identify a live slot transferred to the caller in this
/// instance on its owning thread. Only one handle may take ownership of
/// that slot. For a borrowed index, use [`clone_from_raw`] instead.
pub unsafe fn from_raw(raw: u32) -> JsValue {
    unsafe { JsValue::from_raw(raw) }
}

/// Transfers ownership of `value`'s slot to the caller.
///
/// Release the slot in JavaScript or use [`from_raw`] to return ownership
/// to Rust. Dropping the index alone leaks the slot.
pub fn into_raw(value: JsValue) -> u32 {
    value.into_raw()
}

// This import-module name must match the key generated in rustier_compiler's codegen/transport/wasm.rs.
#[link(wasm_import_module = "./rustier-wasm-rt.mjs")]
unsafe extern "C" {
    fn __rustier_js_set_error(ptr: *const u8, len: usize);
    pub(crate) fn __rustier_js_new_number(value: f64) -> u32;
    pub(crate) fn __rustier_js_new_i64(value: i64) -> u32;
    pub(crate) fn __rustier_js_new_u64(value: u64) -> u32;
    pub(crate) fn __rustier_js_i64(handle: u32, invalid: *mut u8) -> i64;
    pub(crate) fn __rustier_js_u64(handle: u32, invalid: *mut u8) -> u64;
    pub(crate) fn __rustier_js_new_i128(low: u64, high: i64) -> u32;
    pub(crate) fn __rustier_js_new_u128(low: u64, high: u64) -> u32;
    pub(crate) fn __rustier_js_bigint_two_words(handle: u32, words: *mut [u64; 2]) -> i32;
    pub(crate) fn __rustier_js_new_string(ptr: *const u8, len: usize) -> u32;
    pub(crate) fn __rustier_js_new_boolean(value: bool) -> u32;
    pub(crate) fn __rustier_js_new_symbol(ptr: *const u8, len: usize, has_description: bool)
    -> u32;
    pub(crate) fn __rustier_js_null() -> u32;
    pub(crate) fn __rustier_js_undefined() -> u32;
    pub(crate) fn __rustier_js_new_object() -> u32;
    pub(crate) fn __rustier_js_type_of(handle: u32) -> JsValueType;
    pub(crate) fn __rustier_js_number(handle: u32) -> f64;
    pub(crate) fn __rustier_js_boolean(handle: u32) -> bool;
    pub(crate) fn __rustier_js_string_encode(handle: u32) -> u32;
    pub(crate) fn __rustier_js_buffer_length(handle: u32) -> f64;
    pub(crate) fn __rustier_js_buffer_copy(handle: u32, ptr: *mut u8, len: usize);
    pub(crate) fn __rustier_js_read_buffer(handle: u32, fields: *mut [u64; 3]) -> bool;
    pub(crate) fn __rustier_js_attach_buffer(
        kind: u32,
        len: usize,
        address: usize,
        capacity_bytes: usize,
        align: u32,
        failed: *mut u32,
    ) -> u32;
    pub(crate) fn __rustier_js_free_buffer(handle: u32);
    pub(crate) fn __rustier_js_exception_message(handle: u32) -> u32;
    pub(crate) fn __rustier_js_clone_ref(handle: u32) -> u32;
    pub(crate) fn __rustier_js_drop_ref(handle: u32);
}
