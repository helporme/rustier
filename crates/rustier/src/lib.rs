//! Public Rust API for Rustier.

pub mod prelude;

#[doc(hidden)]
pub mod __private;

pub use rustier_js as js;
pub use rustier_js::{buffer, handle, js, platform};

pub mod convert {
    pub use rustier_ext::convert::{FromJs, ToJs};
    pub use rustier_js_proc::{FromJs, ToJs};
}

pub use buffer::{Allocation, JsBuffer, JsBufferElement, JsBufferKind, ToJsBuffer};
pub use convert::{FromJs, ToJs};
pub use handle::RsValueHandle;
pub use js::{JsBigInt, JsCallError, JsEnv, JsMacro, JsValue, JsValueType};
