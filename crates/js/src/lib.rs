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

#![allow(incomplete_features)]
#![feature(
    adt_const_params,
    associated_type_defaults,
    unsized_const_params,
    min_specialization,
    array_try_from_fn
)]

pub mod buffer;
mod call;
pub mod convert;
mod env;
mod error;
pub mod handle;
pub mod platform;
pub mod repr;
mod value;

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use call::JsMacro;
pub use convert::{Decoder, Encoder, Js, Repr};
pub use env::JsEnv;
pub use error::JsError;
pub use handle::Rs;
pub use value::{JsValue, JsValueType};

#[doc(hidden)]
pub mod __private {
    pub use crate::call::Call;
    pub use crate::convert::add;
    pub use crate::convert::bridge::{
        Adapter, DefaultShape, Probe, Recursive, Reply, Slot, UnitEnum, invoke, scalar,
    };
    pub use crate::handle::borrow::RustHandle;
    pub use rustier_js_proc::__expand_js;
}

/// Creates a JavaScript call that can be executed once.
///
/// Each `@{expression}` is evaluated when the call is created. The call
/// takes ownership of the result. Pass a [`JsValue`] by value, or clone
/// its handle if you still need it in Rust. `&JsValue` and `&mut JsValue`
/// are not accepted.
///
/// * `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `f32` and `f64` become numbers.
/// * `i64`, `u64`, `i128`, `u128`, `isize` and `usize` become bigints.
/// * `bool` becomes a boolean.
/// * `String`, `&str` and `char` become strings.
/// * `()` becomes `undefined`.
/// * Other inputs use [`Js`]. Use [`Rs`] for opaque handles.
///
/// # Examples
///
/// A `return` with a value produces a [`JsValue`] by default. To decode it
/// as a Rust type implementing [`Js`], put the type and a semicolon before
/// the JavaScript body. A conversion failure returns a [`JsError`].
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsValue, js};
///
/// fn greet(env: JsEnv, name: String) -> Result<JsValue, JsError> {
///     let call = js!(return "Hello, " + @{name});
///     call.at(env)
/// }
///
/// fn numbers(env: JsEnv) -> Result<Vec<u32>, JsError> {
///     js!(Vec<u32>; return [1, 2, 3]).at(env)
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
