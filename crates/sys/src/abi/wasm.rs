pub use crate::buffer::{allocate_buffer_bytes, free_buffer_bytes};
use crate::{JsEnv, JsValue, imports::__rustier_js_set_error};

pub type LocalValue<'scope> = &'scope JsValue;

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
