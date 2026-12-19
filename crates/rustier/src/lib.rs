//! Calling JavaScript from Rust and exchanging values with it.
//!
//! A [`JsValue`] represents a value in a JavaScript environment. To convert
//! a Rust value, pass a [`JsEnv`] to [`JsValue::from`]. To use the same
//! environment as an existing value, call [`JsValue::env`].
//!
//! The [`js!`] macro lets you use these values in JavaScript. In a Rust
//! function, call [`at`](JsMacro::at) to run the JavaScript in the given
//! environment.
//!
//! ```
//! use rustier::prelude::*;
//!
//! fn has_name(object: JsValue) -> Result<bool, JsError> {
//!     let env = object.env();
//!     js!(bool; return Object.hasOwn(@{object}, "name")).at(env)
//! }
//! ```
//!
//! # Choosing a representation
//!
//! * Use [`trait@Js`] to convert data such as strings,
//!   vectors and structs. For instance, `Vec<u8>` converts to an ordinary
//!   JavaScript array.
//! * Use [`ToJsBuffer`] to give JavaScript access to the elements of a
//!   vector without copying them. A [`JsBuffer<u8>`](JsBuffer) appears in
//!   JavaScript as a `Uint8Array`.
//! * Use [`Rs`] to let JavaScript hold a Rust value and pass it
//!   back to Rust without converting it.
//!
//! The [`prelude`] contains the traits, types and macros used in most
//! examples. Examples that use `env` without defining it assume a
//! [`JsEnv`] supplied by the caller.

pub mod prelude;

#[doc(hidden)]
pub mod __private;

pub use rustier_js as js;
pub use rustier_js::{buffer, handle, js, platform, repr};

/// Conversions between Rust and JavaScript values.
///
/// The [`Js`](trait@Js) trait can be derived for structs and enums.
///
/// # Examples
///
/// Converting a Rust vector to a JavaScript array and reading it back
/// as a fixed-size array:
///
/// ```
/// use rustier::{JsValue, JsError, JsEnv};
///
/// fn coordinates(env: JsEnv) -> Result<[i32; 2], JsError> {
///     JsValue::from(env, vec![3, 4])?.to()
/// }
/// ```
pub mod convert {
    pub use rustier_js::convert::{Decoder, Encoder, Js, Layout, Opaque, Repr};
    pub use rustier_js_proc::Js;
}

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use convert::{Decoder, Encoder, Js, Repr};
pub use handle::Rs;
pub use js::{JsEnv, JsError, JsMacro, JsValue, JsValueType};
