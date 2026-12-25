//! Low-level interface between Rustier's generated code and the runtime.
//!
//! The compiler selects an [`Adapter`] for each call and uses the functions
//! for the current target to pass arguments and results. These interfaces
//! must match the compiler version. For ordinary calls use
//! [`js!`](crate::js!) instead.

pub use rustier_js::abi::*;
pub use rustier_sys::abi::*;
pub use rustier_sys::{JsEnv as SysEnv, JsValue as SysValue};
