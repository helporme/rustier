//! Portable JavaScript interaction primitives.

pub mod buffer;
mod call;
mod env;
mod error;
pub mod handle;
pub mod platform;
mod value;

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use call::JsMacro;
pub use env::JsEnv;
pub use error::JsCallError;
pub use handle::RsValueHandle;
pub use value::{JsBigInt, JsValue, JsValueType};

#[doc(hidden)]
pub mod __private {
    pub use crate::call::Input;
    pub use crate::handle::borrow::RustHandle;
    pub use rustier_js_proc::__expand_js;
}

/// Creates a deferred JavaScript call. Each `@{expr}` is evaluated once, in
/// order, and moved into the call. Inputs must be `'static`.
///
/// Call `.at(env)` to execute the JavaScript body. For example,
/// `js!(return @{x} + 1).at(env)` returns the JavaScript result or an error.
#[macro_export]
macro_rules! js {
    ($($body:tt)*) => { $crate::__private::__expand_js!($crate $($body)*) };
}
