//! Conversions to and from [`JsValue`].
//!
//! [`ToJs`] and [`FromJs`] are independent. For instance, a `&str` can be
//! copied into a JavaScript string, but reading a string produces an owned
//! [`String`] rather than a borrow into JavaScript memory.
//!
//! # Representations
//!
//! | Rust | JavaScript |
//! | --- | --- |
//! | `bool` | Boolean |
//! | `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `f32`, `f64` | Number |
//! | `i64`, `u64`, `i128`, `u128`, `isize`, `usize` | Bigint |
//! | `char`, `String`, `&str` | String |
//! | `()`, `None` | `undefined` |
//! | `Some(value)` | The representation of `value` |
//! | `Vec<T>`, `[T; N]`, tuples of 1 to 12 elements | Array |
//! | `HashSet`, `BTreeSet` | `Set` |
//! | `HashMap`, `BTreeMap` with `String` or `&str` keys | Object |
//! | Other `HashMap` and `BTreeMap` types | `Map` |
//! | [`JsBuffer<T>`](rustier_js::JsBuffer) | Rustier typed array |
//! | [`RsValueHandle<T>`](rustier_js::RsValueHandle) | Opaque Rust handle |
//!
//! Reading `null` or `undefined` produces `None` for an `Option<T>` and
//! `()` for the unit type. In particular, `Some(())` and `None` both
//! convert to `undefined` and cannot be distinguished on the way back.
//!
//! Integer conversions reject fractional or out-of-range values. A finite
//! number that rounds to infinity is rejected when reading an `f32`.
//! Reading a `char` requires a string containing one Unicode scalar value.
//!
//! Arrays and tuples require the exact number of elements. A vector
//! accepts any array length. A map with `String` keys reads the object's
//! own enumerable string properties, not inherited properties.
//!
//! # Examples
//!
//! ```
//! use rustier_ext::{FromJs, ToJs};
//! use rustier_js::{JsCallError, JsEnv};
//!
//! fn example(env: JsEnv) -> Result<(), JsCallError> {
//!     let pair = (3_i32, 4_i32).to_js(env)?;
//!     assert!(<[i32; 3]>::from_js(pair.clone()).is_err());
//!     assert_eq!(<[i32; 2]>::from_js(pair)?, [3, 4]);
//!     Ok(())
//! }
//! ```

mod buffer;
mod collections;
pub(crate) mod derive;
mod handle;
mod numeric;
mod primitives;

use rustier_js::{JsCallError, JsEnv, JsValue, JsValueType};

pub(crate) type Result<T> = std::result::Result<T, JsCallError>;

/// A type that can be converted into a JavaScript value.
///
/// Implement this trait to choose the JavaScript representation of a Rust
/// type. The conversion consumes `self`. To keep the original value, you
/// can implement `ToJs` for a reference instead.
///
/// # Examples
///
/// Representing a newtype as a number rather than an array:
///
/// ```
/// # use rustier_ext::ToJs;
/// # use rustier_js::{JsCallError, JsEnv, JsValue};
/// struct Port(u16);
///
/// impl ToJs for Port {
///     fn to_js(self, env: JsEnv) -> Result<JsValue, JsCallError> {
///         self.0.to_js(env)
///     }
/// }
/// ```
pub trait ToJs {
    /// Converts `self` into a value in `env`.
    ///
    /// # Errors
    ///
    /// Returns an error if `self` cannot be represented in `env`. For
    /// example, an existing [`JsValue`] must belong to `env`. A collection
    /// conversion can also fail while converting one of its elements.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_ext::ToJs;
    /// # use rustier_js::{JsCallError, JsEnv, JsValueType};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// assert_eq!(42_u32.to_js(env)?.type_of(), JsValueType::Number);
    /// assert_eq!(42_u64.to_js(env)?.type_of(), JsValueType::Bigint);
    /// # Ok(()) }
    /// ```
    fn to_js(self, env: JsEnv) -> Result<JsValue>;
}

/// A type that can be constructed from a JavaScript value.
///
/// The built-in conversions check the JavaScript type without coercion.
/// For example, `u16` accepts the number `80`, but not the string `"80"`
/// or the bigint `80n`.
///
/// # Examples
///
/// ```
/// # use rustier_ext::FromJs;
/// # use rustier_js::{JsCallError, JsValue};
/// struct Port(u16);
///
/// impl FromJs for Port {
///     fn from_js(value: JsValue) -> Result<Self, JsCallError> {
///         u16::from_js(value).map(Port)
///     }
/// }
/// ```
pub trait FromJs: Sized {
    /// Attempts to construct `Self` from `value`, consuming the handle.
    ///
    /// # Errors
    ///
    /// Returns an error if the value is not a valid representation of
    /// `Self`. Reading properties may also invoke JavaScript getters and
    /// propagate their exceptions.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_ext::FromJs;
    /// # use rustier_js::{JsCallError, JsEnv, JsValue};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let value = JsValue::null(env);
    /// assert!(String::from_js(value.clone()).is_err());
    /// assert_eq!(Option::<String>::from_js(value)?, None);
    /// # Ok(()) }
    /// ```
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
