//! Commonly used items for working with JavaScript.
//!
//! Importing the prelude brings the conversion traits and their derive
//! macros into scope, as well as the extension traits for buffers and
//! Rust handles. Platform-specific extensions must be imported separately
//! from [`crate::platform`].
//!
//! ```
//! use rustier::prelude::*;
//!
//! fn read_bytes(value: JsValue) -> Result<Vec<u8>, JsCallError> {
//!     Vec::from_js(value)
//! }
//! ```

pub use crate::{
    FromJs, JsBuffer, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs,
    ToJsBuffer, buffer::JsValueBufferExt, handle::JsValueHandleExt, js,
};
