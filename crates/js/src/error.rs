use crate::JsValue;
use rustier_sys::JsHandleError;
use std::{error::Error, fmt};

/// An error returned by a JavaScript call or a conversion.
///
/// When JavaScript throws a string, the string becomes the error message.
/// For other exceptions, Rustier looks for a string-valued `message`
/// property and falls back to a generic message. The error does not retain
/// the exception object.
#[derive(Debug)]
pub struct JsError(String);

impl JsError {
    /// Creates an error with the given message.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js as rustier;
    /// use rustier::JsError;
    ///
    /// let error = JsError::new("expected a name");
    /// assert_eq!(error.to_string(), "expected a name");
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// Reports a call made before the native addon has bound its JavaScript imports.
    #[doc(hidden)]
    pub fn unbound() -> Self {
        Self("Rustier imports have not been bound for this environment".into())
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for JsError {}

impl From<JsValue> for JsError {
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

impl From<JsHandleError> for JsError {
    fn from(error: JsHandleError) -> Self {
        match error {
            JsHandleError::Message(message) => Self::new(message),
            JsHandleError::Exception(value) => {
                let thrown: JsValue = value.into();
                Self::from(thrown)
            }
        }
    }
}
