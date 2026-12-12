//! Internal interface used by generated bridge code and macro expansions.

pub use crate::convert::derive::{
    array, check_length, check_object, own_field, put, read_field, read_handle,
};
pub use crate::handle::borrow::RustHandle;
pub use crate::js::call::{Input, write_handle};
#[cfg(not(target_family = "wasm"))]
pub use crate::sys::abi::{
    NodeFunction, allocate_buffer, allocate_static_data, env_from_raw, free_buffer,
    into_napi_value, napi_sys, static_data, throw_error,
};
pub use crate::sys::abi::{TransportError, i128, u128};
#[cfg(target_family = "wasm")]
pub use crate::sys::abi::{
    allocate_buffer_bytes, clone_from_raw, env, free_buffer_bytes, from_raw, into_raw, set_error,
};
pub use rustier_js_proc::__expand_js;
