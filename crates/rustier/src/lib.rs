//! Calling JavaScript from Rust and exchanging values with it.
//!
//! A [`JsValue`] represents a value in a JavaScript environment. To create a
//! value, pass a [`JsEnv`] to one of the constructors on `JsValue`. To use
//! the same environment as an existing value, call [`JsValue::env`].
//!
//! The [`js!`] macro lets you use these values in JavaScript. In a Rust
//! function, call [`at`](JsMacro::at) to run the JavaScript in the given
//! environment.
//!
//! ```
//! use rustier::prelude::*;
//!
//! fn has_name(object: JsValue) -> Result<bool, JsCallError> {
//!     let env = object.env();
//!     let result = js!(return Object.hasOwn(@{object}, "name")).at(env)?;
//!     bool::from_js(result)
//! }
//! ```
//!
//! # Choosing a representation
//!
//! * Use [`trait@ToJs`] and [`trait@FromJs`] to convert data such as strings,
//!   vectors and structs. For instance, `Vec<u8>` converts to an ordinary
//!   JavaScript array.
//! * Use [`ToJsBuffer`] to give JavaScript access to the elements of a
//!   vector without copying them. A [`JsBuffer<u8>`](JsBuffer) appears in
//!   JavaScript as a `Uint8Array`.
//! * Use [`RsValueHandle`] to let JavaScript hold a Rust value and pass it
//!   back to Rust without converting it.
//!
//! The [`prelude`] contains the traits, types and macros used in most
//! examples. Examples that use `env` without defining it assume a
//! [`JsEnv`] supplied by the caller.

pub mod prelude;

#[doc(hidden)]
pub mod __private;

pub use rustier_js as js;
pub use rustier_js::{buffer, handle, js, platform};

/// Conversions between Rust and JavaScript values.
///
/// The [`ToJs`](trait@ToJs) and [`FromJs`](trait@FromJs) traits can be
/// derived for structs and enums. The two derives use the same representation,
/// so a single set of `#[js]` attributes applies in both directions.
/// See [`rustier_ext::convert`] for the representations of primitives and
/// collections.
///
/// # Examples
///
/// Converting a Rust vector to a JavaScript array and reading it back
/// as a fixed-size array:
///
/// ```
/// use rustier::{FromJs, JsCallError, JsEnv, ToJs};
///
/// fn coordinates(env: JsEnv) -> Result<[i32; 2], JsCallError> {
///     let array = vec![3, 4].to_js(env)?;
///     <[i32; 2]>::from_js(array)
/// }
/// ```
pub mod convert {
    pub use rustier_ext::convert::{FromJs, ToJs};
    pub use rustier_js_proc::{FromJs, ToJs};
}

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use convert::{FromJs, ToJs};
pub use handle::RsValueHandle;
pub use js::{JsBigInt, JsCallError, JsEnv, JsMacro, JsValue, JsValueType};
