//! The Rust companion to the [Rustier JavaScript package](https://rustier.dev/docs).
//!
//! Rustier lets you write Rust inside JavaScript or TypeScript. It compiles
//! the Rust code to WebAssembly or a native Node.js addon as part of your
//! Vite or tsdown build.
//!
//! Use this crate to call JavaScript from Rust with [`js!`] and to
//! [convert values](convert) between the two languages.

pub mod abi;
pub mod prelude;

#[doc(hidden)]
pub mod __private {
    pub use rustier_js::__private::{Adapter, Call, DefaultShape, Probe, invoke};
    pub use rustier_js_proc::__js_in_rs;
}

pub use rustier_js as js;
pub use rustier_js::{buffer, handle, js, platform, repr, utils};

/// Conversions between Rust and JavaScript values.
///
/// See [`Js`](trait@Js) for the mapping between built-in types and
/// [`#[derive(Js)]`](derive@Js) for customizing field and variant names.
/// For a manual implementation, see [`Encoder`] and [`Decoder`].
///
/// # Examples
///
/// When the property names are not known in advance, read an object
/// such as `{ apples: 3, pears: 4 }` into a map.
///
/// ```
/// use rustier::{JsError, JsRef};
/// use std::collections::BTreeMap;
///
/// fn counts(value: JsRef) -> Result<BTreeMap<String, u32>, JsError> {
///     value.to()
/// }
/// ```
pub mod convert {
    pub use rustier_js::convert::{Decoder, Encoder, Js, Layout, Opaque, Repr};
    pub use rustier_js_proc::Js;
}

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use convert::{Decoder, Encoder, Js, Repr};
pub use handle::Rs;
pub use js::{JsEnv, JsError, JsMacro, JsRef, JsValue, JsValueType};
