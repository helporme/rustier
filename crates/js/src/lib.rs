//! JavaScript values, function calls and shared storage.
//!
//! [`JsValue`] keeps a JavaScript value alive. Cloning the handle does not
//! copy the object it refers to. Use [`js!`] to access properties, call
//! functions or create new values in the same [`JsEnv`].
//!
//! ```
//! use rustier_js::{JsCallError, JsValue, js};
//!
//! fn keys(object: JsValue) -> Result<JsValue, JsCallError> {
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

/// Creates a JavaScript call that can be executed once.
///
/// The arguments form the body of a JavaScript function. Use `@{expr}` to
/// insert the value of a Rust expression. Rust evaluates the expressions
/// once, from left to right, when the call is created. The JavaScript runs
/// only when you call [`at`](JsMacro::at).
///
/// Each expression must produce an owned value of a `'static` type. In
/// particular, use a [`String`] rather than a `&str`. Passing a [`JsValue`]
/// preserves its identity.
///
/// * `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `f32` and `f64` become numbers.
/// * `i64`, `u64`, `i128`, `u128` and `usize` become bigints.
/// * `bool` and `String` become booleans and strings. `()` becomes `undefined`.
/// * Other Rust values are passed as opaque [handles](crate::handle).
///   In particular, interpolating a vector does not create an array.
///
/// # Examples
///
/// Returning a value from JavaScript:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsCallError, JsEnv, JsValue, js};
///
/// fn greet(env: JsEnv, name: String) -> Result<JsValue, JsCallError> {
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
/// use rustier::{JsCallError, JsEnv, JsValue, js};
///
/// fn point(env: JsEnv, x: i32) -> Result<JsValue, JsCallError> {
///     let point = js!({ x: @{x} }).at(env)?;
///     js!(@{point.clone()}.y = 0).at(env)?;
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
