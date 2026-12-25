//! Commonly used items for working with JavaScript.
//!
//! `use rustier::prelude::*;` brings both the [`Js`](trait@crate::Js)
//! trait and its [derive macro](derive@crate::Js) into scope. Import
//! [platform-specific extensions](crate::platform) separately.
//!
//! ```
//! use rustier::prelude::*;
//!
//! fn read_bytes(value: JsRef) -> Result<Vec<u8>, JsError> {
//!     value.to()
//! }
//! ```

#[doc(no_inline)]
pub use crate::{
    Js, JsBuffer, JsEnv, JsError, JsMacro, JsRef, JsValue, JsValueType, Rs, ToJsBuffer,
    handle::{IntoHandle, JsValueHandleExt, take},
    js,
};
