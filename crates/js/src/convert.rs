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
//! | [`JsBuffer<T>`](crate::JsBuffer) | Zero-copy typed array |
//! | [`Rs<T>`](crate::Rs) | Opaque Rust value handle |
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
//! use rustier_js::{FromJs, JsError, JsEnv, ToJs};
//!
//! fn example(env: JsEnv) -> Result<(), JsError> {
//!     let pair = (3_i32, 4_i32).to_js(env)?;
//!     assert!(<[i32; 3]>::from_js(pair.clone()).is_err());
//!     assert_eq!(<[i32; 2]>::from_js(pair)?, [3, 4]);
//!     Ok(())
//! }
//! ```

mod collections;
pub(crate) mod derive;
mod option;
mod primitives;

use crate::{JsEnv, JsError, JsValue, call::Input};
use std::borrow::Cow;

type Result<T> = std::result::Result<T, JsError>;

/// A type that can be converted into a JavaScript value.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsError, JsEnv, JsValue, ToJs};
/// struct Port(u16);
///
/// impl ToJs for Port {
///     fn to_js(self, env: JsEnv) -> Result<JsValue, JsError> {
///         self.0.to_js(env)
///     }
/// }
/// ```
pub trait ToJs {
    /// Converts `self` into a value in `env`.
    ///
    /// # Errors
    ///
    /// Returns an error if `self` cannot be represented in `env`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, JsValueType, ToJs};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// assert_eq!(42_u32.to_js(env)?.type_of(), JsValueType::Number);
    /// assert_eq!(42_u64.to_js(env)?.type_of(), JsValueType::Bigint);
    /// # Ok(()) }
    /// ```
    fn to_js(self, env: JsEnv) -> Result<JsValue>;

    #[doc(hidden)]
    fn __input<'a>(self, env: JsEnv) -> Result<Input<'a>>
    where
        Self: Sized + 'a,
    {
        Ok(Input::Value(Cow::Owned(self.to_js(env)?.into())))
    }
}

/// A type that can be constructed from a JavaScript value.
///
/// # Examples
///
/// ```
/// # use rustier_js::{FromJs, JsError, JsValue};
/// struct Port(u16);
///
/// impl FromJs for Port {
///     fn from_js(value: JsValue) -> Result<Self, JsError> {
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
    /// `Self`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{FromJs, JsError, JsEnv, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let value = js!(return null).at(env)?;
    /// assert!(String::from_js(value.clone()).is_err());
    /// assert_eq!(Option::<String>::from_js(value)?, None);
    /// # Ok(()) }
    /// ```
    fn from_js(value: JsValue) -> Result<Self>;
}

impl ToJs for JsValue {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        if self.env() != env {
            return Err(JsError::new("JsValue belongs to another environment"));
        }
        Ok(self)
    }
}

impl FromJs for JsValue {
    fn from_js(value: JsValue) -> Result<Self> {
        Ok(value)
    }
}

impl ToJs for &JsValue {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.clone().to_js(env)
    }

    fn __input<'a>(self, env: JsEnv) -> Result<Input<'a>>
    where
        Self: 'a,
    {
        if self.env() != env {
            return Err(JsError::new("JsValue belongs to another environment"));
        }
        Ok(Input::Value(Cow::Borrowed(self.as_ref())))
    }
}

impl ToJs for &mut JsValue {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        (&*self).to_js(env)
    }

    fn __input<'a>(self, env: JsEnv) -> Result<Input<'a>>
    where
        Self: 'a,
    {
        (&*self).__input(env)
    }
}
