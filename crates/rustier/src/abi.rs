//! Low-level interface between Rustier's generated code and the runtime.
//!
//! The compiler selects an [`Adapter`] for each call and uses the functions
//! for the current target to pass arguments and results. These interfaces
//! must match the compiler version. For ordinary calls use
//! [`js!`](crate::js!) instead.

pub use rustier_js::abi::*;
pub use rustier_sys::JsValue as SysValue;
pub use rustier_sys::abi::TransportError;
#[cfg(not(target_family = "wasm"))]
pub use rustier_sys::abi::{
    HandleScope, LocalValue, NodeFunction, allocate_buffer, allocate_static_data, env_from_raw,
    free_buffer, free_local_buffer, into_napi_value, napi_sys, static_data, throw_error,
};
#[cfg(target_family = "wasm")]
pub use rustier_sys::abi::{
    allocate_buffer_bytes, clone_from_raw, env, free_buffer_bytes, from_raw, into_raw, set_error,
};
