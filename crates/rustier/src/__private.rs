//! Internal interface used by generated bridge code and macro expansions.

pub use rustier_js::__private::{
    Capture, CaptureOwned, Input, RustHandle, array, check_length, check_object, object, own_field,
    put, read_field, read_handle, write_handle,
};
pub use rustier_js_proc::__js_in_rs;
pub use rustier_sys::JsValue as SysValue;
pub use rustier_sys::abi::TransportError;
#[cfg(not(target_family = "wasm"))]
pub use rustier_sys::abi::{
    NodeFunction, allocate_buffer, allocate_static_data, env_from_raw, free_buffer,
    into_napi_value, napi_sys, static_data, throw_error,
};
#[cfg(target_family = "wasm")]
pub use rustier_sys::abi::{
    allocate_buffer_bytes, clone_from_raw, env, free_buffer_bytes, from_raw, into_raw, set_error,
};
