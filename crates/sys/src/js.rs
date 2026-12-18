//! Handles to JavaScript environments and values.
//!
//! The constructors on [`JsValue`] create values in the supplied [`JsEnv`].
//! The accessors check the type rather than applying JavaScript coercions.
//!
//! ```
//! use rustier_sys::{JsEnv, JsValue, JsValueType};
//!
//! fn check(env: JsEnv) {
//!     let value = JsValue::u64(env, u64::MAX);
//!     assert_eq!(value.type_of(), JsValueType::Bigint);
//!     assert_eq!(value.as_u64(), Some(u64::MAX));
//!     assert_eq!(value.as_i64(), None);
//! }
//! ```

#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub use node::{JsEnv, JsValue};
#[cfg(target_family = "wasm")]
pub use wasm::{JsEnv, JsValue};

/// The type of a JavaScript value.
///
/// Unlike JavaScript's `typeof`, this classification distinguishes `null`
/// from an object. It does not distinguish an array from other objects.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u32)]
pub enum JsValueType {
    /// A string primitive.
    String = 0,
    /// A double-precision number, including `NaN` and the infinities.
    Number = 1,
    /// An arbitrary-precision integer, such as `42n`.
    Bigint = 2,
    /// `true` or `false`.
    Boolean = 3,
    /// A symbol primitive.
    Symbol = 4,
    /// The value `undefined`.
    Undefined = 5,
    /// The value `null`.
    Null = 6,
    /// A non-callable object, including an array or typed array.
    Object = 7,
    /// A function or other callable object.
    Function = 8,
}

/// An error encountered while creating or using a JavaScript handle.
#[derive(Debug)]
pub enum JsHandleError {
    /// A description of a failure detected by the runtime.
    Message(&'static str),
    /// The value thrown by JavaScript, which need not be an `Error` object.
    Exception(JsValue),
}

impl From<JsValue> for JsHandleError {
    fn from(value: JsValue) -> Self {
        Self::Exception(value)
    }
}

impl JsValue {
    /// Returns the bigint as a `u128`, or `None` if the value is not a
    /// bigint or is outside the range of `u128`.
    pub fn as_u128(&self) -> Option<u128> {
        let (negative, magnitude) = self.bigint_parts()?;
        (!negative).then_some(magnitude)
    }

    /// Returns the bigint as an `i128`, or `None` if the value is not a
    /// bigint or is outside the range of `i128`.
    pub fn as_i128(&self) -> Option<i128> {
        signed_bigint(self.bigint_parts()?)
    }
}

fn signed_bigint((negative, magnitude): (bool, u128)) -> Option<i128> {
    if negative && magnitude == i128::MIN.unsigned_abs() {
        return Some(i128::MIN);
    }
    let value = i128::try_from(magnitude).ok()?;
    Some(if negative { -value } else { value })
}
