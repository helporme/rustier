//! Commonly used items for working with JavaScript.
//!
//! Importing the prelude brings the conversion traits and their derive
//! macros into scope, as well as the extension trait for Rust handles.
//! Platform-specific extensions must be imported separately
//! from [`crate::platform`].
//!
//! ```
//! use rustier::prelude::*;
//!
//! fn read_bytes(value: JsValue) -> Result<Vec<u8>, JsError> {
//!     value.to()
//! }
//! ```

pub use crate::{
    Js, JsBuffer, JsEnv, JsError, JsMacro, JsValue, JsValueType, Rs, ToJsBuffer,
    handle::JsValueHandleExt, js,
};
