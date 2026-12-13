//! JavaScript values, function calls and shared storage.
//!
//! [`JsValue`] keeps a JavaScript value alive. Cloning the handle does not
//! copy the object it refers to. Use [`js!`] to access properties, call
//! functions or create new values in the same [`JsEnv`].
//!
//! ```
//! use rustier_js::{JsError, JsValue, js};
//!
//! fn keys(object: JsValue) -> Result<JsValue, JsError> {
//!     let env = object.env();
//!     js!(return Object.keys(@{object})).at(env)
//! }
//! ```
//!
//! The [`buffer`] module provides typed arrays backed by storage accessible
//! to Rust. The [`handle`] module lets JavaScript retain a Rust value
//! without exposing its contents. For access to the underlying runtime,
//! see [`platform`].
//!
//! Examples for items reexported by `rustier` use that crate's paths.
//! If you depend on `rustier_js` directly, use `rustier_js` in place of
//! `rustier` in those imports.

#![feature(min_specialization)]

pub mod buffer;
mod call;
pub mod convert;
mod env;
mod error;
pub mod handle;
pub mod platform;
mod value;

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use call::JsMacro;
pub use convert::{FromJs, ToJs};
pub use env::JsEnv;
pub use error::JsError;
pub use handle::RsValueHandle;
pub use value::{JsValue, JsValueType};

#[doc(hidden)]
pub mod __private {
    pub use crate::call::{Capture, CaptureOwned, Input};
    pub use crate::convert::derive::{
        array, check_length, check_object, object, own_field, put, read_field, read_handle,
        write_handle,
    };
    pub use crate::handle::borrow::RustHandle;
    pub use rustier_js_proc::__expand_js;
}

/// Creates a JavaScript call that can be executed once.
///
/// * `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `f32` and `f64` become numbers.
/// * `i64`, `u64`, `i128`, `u128` and `usize` become bigints.
/// * `bool` becomes a boolean.
/// * `String` becomes a string.
/// * `()` becomes `undefined`.
/// * Other Rust values are passed as opaque [handles](crate::handle).
///
/// # Examples
///
/// Returning a value from JavaScript:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsValue, js};
///
/// fn greet(env: JsEnv, name: String) -> Result<JsValue, JsError> {
///     let call = js!(return "Hello, " + @{name});
///     call.at(env)
/// }
/// ```
///
/// A single object literal is returned without an explicit `return`.
/// A body without a return value produces `()`:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsValue, js};
///
/// fn point(env: JsEnv, x: i32) -> Result<JsValue, JsError> {
///     let point = js!({ x: @{x} }).at(env)?;
///     js!(@{&point}.y = 0).at(env)?;
///     Ok(point)
/// }
/// ```
///
/// Inside a Rustier `rs` template, the enclosing call supplies the
/// environment and executes `js!` directly. Omit `.at(env)` there.
#[macro_export]
macro_rules! js {
    ($($body:tt)*) => { $crate::__private::__expand_js!($crate $($body)*) };
}
