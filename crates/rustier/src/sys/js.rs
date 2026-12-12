#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub(crate) use node::{JsEnv, JsValue};
#[cfg(target_family = "wasm")]
pub(crate) use wasm::{JsEnv, JsValue};

#[derive(Debug)]
pub(crate) enum JsHandleError {
    Message(&'static str),
    Exception(JsValue),
}

impl From<JsValue> for JsHandleError {
    fn from(value: JsValue) -> Self {
        Self::Exception(value)
    }
}

impl JsValue {
    pub fn as_u128(&self) -> Option<u128> {
        let (negative, magnitude) = self.bigint_parts()?;
        (!negative).then_some(magnitude)
    }

    pub fn as_i128(&self) -> Option<i128> {
        let (negative, magnitude) = self.bigint_parts()?;
        if negative && magnitude == i128::MIN.unsigned_abs() {
            return Some(i128::MIN);
        }
        let value = i128::try_from(magnitude).ok()?;
        Some(if negative { -value } else { value })
    }
}
