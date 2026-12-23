//! Access to the JavaScript value table of a WebAssembly instance.

use super::sealed::Sealed;
use crate::JsValue;

/// WebAssembly-specific extensions to [`JsValue`].
pub trait JsValueExt: Sealed {
    /// Returns the index of this handle in the instance's value table.
    ///
    /// Keep this handle alive while using the index. Dropping it allows
    /// the slot to be reused, even if a clone still refers to the same
    /// JavaScript object. Do not use the index to compare object identity.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::{JsValue, platform::wasm::JsValueExt};
    ///
    /// fn inspect(value: &JsValue, read: impl FnOnce(u32)) {
    ///     read(value.as_raw());
    /// }
    /// ```
    fn as_raw(&self) -> u32;
}

impl JsValueExt for JsValue {
    fn as_raw(&self) -> u32 {
        self.as_ref().as_raw()
    }
}
