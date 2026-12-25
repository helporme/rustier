//! JavaScript values, function calls and shared storage.
//!
//! Use [`js!`] to operate on a [`JsRef`] in its own [`JsEnv`].
//! See [`Js`] for the built-in conversions.
//!
//! ```
//! use rustier_js::{JsError, JsRef, js};
//!
//! fn keys(object: JsRef) -> Result<JsRef, JsError> {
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
//! The `rustier` crate re-exports these items and provides `#[derive(Js)]`.
//! Examples using `env` assume a [`JsEnv`] supplied by the caller.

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
pub use value::{JsRef, JsValue, JsValueType};

pub mod utils {
    pub mod array;
}

/// Low-level types used by the Rustier compiler and `Js` derive macro.
///
/// For handwritten conversions, use [`convert`] and [`repr`] instead.
pub mod abi {
    pub use crate::convert::bridge::{Adapter, Recursive, Reply, Slot, UnitEnum, scalar};
    pub use crate::handle::borrow::{HandleError, RustHandle};
    use crate::{Js, JsEnv, JsError, JsValue};

    pub fn borrow(inner: rustier_sys::abi::LocalValue<'_>) -> JsValue<'_> {
        JsValue { inner }
    }

    pub fn raw(value: JsValue<'_>) -> Slot {
        value.inner.as_raw()
    }

    /// Converts one argument or result through the generated `js!` adapter.
    /// One side of the conversion is a [`JsRef`](crate::JsRef).
    ///
    /// # Errors
    ///
    /// Returns an error if encoding the input or decoding the result fails.
    #[inline]
    pub fn convert<T: crate::convert::bridge::Argument, U: Js>(
        env: JsEnv,
        value: T,
    ) -> Result<U, JsError> {
        crate::js!(U; return (@{value})).at(env)
    }
}

#[doc(hidden)]
pub mod __private {
    pub use crate::call::Call;
    pub use crate::convert::bridge::{Adapter, DefaultShape, Probe, invoke};
    pub use rustier_js_proc::__expand_js;
}

/// Builds a JavaScript call from a function body and Rust expressions.
///
/// In a Rust function, call [`at`](JsMacro::at) to run the JavaScript once
/// in a [`JsEnv`]. The call returns a `Result` with a [`JsError`] on failure.
///
/// # Arguments
///
/// Each `@{expression}` is evaluated in Rust when the call is built, not
/// when it runs. The result is passed as a value, not inserted as source
/// code. Arguments follow the [conversion rules](Js). You can also pass
/// a `&str` as a string or a `&mut JsBuffer<T>` as a shared typed array.
///
/// Pass a [`JsValue`] by value. Pass a [`JsRef`] as `@{&value}` to keep
/// the handle or `@{value}` to move it into the call.
///
/// # Return value
///
/// * A `return` with a value gives a [`JsRef`]. Returns inside nested
///   functions do not count.
/// * A single object literal, as in `js!({ x: 1 })`, returns that object.
/// * Otherwise the result is `()`. A final expression without `return`
///   does not return its value.
///
/// To convert the result to a specific Rust type, put the type and a
/// semicolon before the JavaScript body. The type must implement [`Js`].
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsRef, js};
///
/// fn greet(env: JsEnv, name: String) -> Result<JsRef, JsError> {
///     let call = js!(return "Hello, " + @{name});
///     call.at(env)
/// }
///
/// fn numbers(env: JsEnv) -> Result<Vec<u32>, JsError> {
///     js!(Vec<u32>; return [1, 2, 3]).at(env)
/// }
/// ```
///
/// Cloning a handle lets you modify an object and return the same object:
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, JsRef, js};
///
/// fn point(env: JsEnv, x: i32) -> Result<JsRef, JsError> {
///     let point = js!({ x: @{x} }).at(env)?;
///     js!(@{point.clone()}.y = 0).at(env)?;
///     Ok(point)
/// }
/// ```
///
/// # Inside an `rs` template
///
/// The `js!` supplied by the template runs immediately in the current
/// environment. The fully qualified `rustier::js!` still builds a deferred
/// call. These expressions produce the same result:
///
/// ```js
/// import { env, rs } from 'rustier'
///
/// const a = rs`js!(return 2 + 2)`
/// const b = rs`rustier::js!(return 2 + 2).at(${env})`
/// ```
#[macro_export]
macro_rules! js {
    ($($body:tt)*) => { $crate::__private::__expand_js!($crate $($body)*) };
}
