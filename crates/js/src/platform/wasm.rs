use super::sealed::Sealed;
use crate::JsValue;

/// Access to the value table of the current Wasm instance.
pub trait JsValueExt: Sealed {
    /// Borrows the slot without transferring ownership. Keep the value alive
    /// for the entire time the slot is in use.
    fn as_raw(&self) -> u32;
}

impl JsValueExt for JsValue {
    fn as_raw(&self) -> u32 {
        self.as_ref().as_raw()
    }
}
