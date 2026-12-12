//! Public Rust API for Rustier.

#![feature(min_specialization)]

pub mod buffer;
pub mod convert;
pub mod handle;
pub mod js;
pub mod platform;
pub mod prelude;
mod sys;

#[doc(hidden)]
pub mod __private;

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use convert::{FromJs, ToJs};
pub use handle::RsValueHandle;
pub use js::{JsCallError, JsEnv, JsMacro, JsValue, JsValueType};

/// Creates a deferred JavaScript call. Each `@{expr}` is evaluated once, in
/// order, and moved into the call. Inputs must be `'static`.
///
/// Call `.at(env)` to execute the JavaScript body. For example,
/// `js!(return @{x} + 1).at(env)` returns the JavaScript result or an error.
#[macro_export]
macro_rules! js {
    ($($body:tt)*) => { $crate::__private::__expand_js!($crate $($body)*) };
}
