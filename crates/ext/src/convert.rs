//! Conversions between Rust values and JavaScript data.

mod buffer;
mod collections;
pub(crate) mod derive;
mod handle;
mod numeric;
mod primitives;

use rustier_js::{JsCallError, JsEnv, JsValue, JsValueType};

pub(crate) type Result<T> = std::result::Result<T, JsCallError>;

/// Converts an owned Rust value into a JavaScript value.
///
/// Use `#[derive(ToJs)]` to automatically implement for structs and enums.
///
/// ```
/// use rustier_js::{JsCallError, JsEnv, JsValue};
/// use rustier_ext::ToJs;
///
/// // Produces the JavaScript array ["Fluffy", 1].
/// fn cat(env: JsEnv) -> Result<JsValue, JsCallError> {
///     ("Fluffy", 1u32).to_js(env)
/// }
/// ```
pub trait ToJs {
    fn to_js(self, env: JsEnv) -> Result<JsValue>;
}

/// Reads an owned Rust value from JavaScript.
///
/// Use `#[derive(FromJs)]` for structs and enums.
/// ```
/// use rustier_js::{JsCallError, JsValue};
/// use rustier_ext::FromJs;
///
/// // Accepts [3, 4], but not [3, 4.5] or an array of a different length.
/// fn coordinates(value: JsValue) -> Result<[i32; 2], JsCallError> {
///     <[i32; 2]>::from_js(value)
/// }
/// ```
pub trait FromJs: Sized {
    fn from_js(value: JsValue) -> Result<Self>;
}

impl ToJs for JsValue {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        if self.env() != env {
            return Err(JsCallError::new("JsValue belongs to another environment"));
        }
        Ok(self)
    }
}

impl FromJs for JsValue {
    fn from_js(value: JsValue) -> Result<Self> {
        Ok(value)
    }
}

impl<T: ToJs> ToJs for Option<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        match self {
            Some(value) => value.to_js(env),
            None => Ok(JsValue::undefined(env)),
        }
    }
}

impl<T: FromJs> FromJs for Option<T> {
    fn from_js(value: JsValue) -> Result<Self> {
        match value.type_of() {
            JsValueType::Undefined | JsValueType::Null => Ok(None),
            _ => T::from_js(value).map(Some),
        }
    }
}
