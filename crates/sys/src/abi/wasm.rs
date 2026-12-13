pub use crate::buffer::{allocate_buffer_bytes, free_buffer_bytes};
use crate::{JsEnv, JsValue, imports::__rustier_js_set_error};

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
