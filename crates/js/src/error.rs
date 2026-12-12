use crate::JsValue;
use rustier_sys::JsHandleError;
use std::{error::Error, fmt};

/// An error from executing a `js!` call. A thrown JavaScript string or an
/// exception's string `message` is preserved, but not the exception object.
#[derive(Debug)]
pub struct JsCallError(String);

impl JsCallError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// Reports a call made before the native addon has bound its JavaScript imports.
    #[doc(hidden)]
    pub fn unbound() -> Self {
        Self("Rustier imports have not been bound for this environment".into())
    }
}

impl fmt::Display for JsCallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for JsCallError {}

impl From<JsValue> for JsCallError {
    fn from(thrown: JsValue) -> Self {
        let thrown = rustier_sys::JsValue::from(thrown);
        Self(
            thrown
                .to_string()
                .or_else(|| thrown.exception_message())
                .unwrap_or_else(|| "JavaScript snippet threw an exception".into()),
        )
    }
}

impl From<JsHandleError> for JsCallError {
    fn from(error: JsHandleError) -> Self {
        match error {
            JsHandleError::Message(message) => Self::new(message),
            JsHandleError::Exception(value) => Self::from(JsValue::from(value)),
        }
    }
}
