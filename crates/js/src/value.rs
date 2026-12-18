use crate::{Decoder, Js, JsEnv, JsError};
pub use rustier_sys::JsValueType;
use rustier_sys::js as js_imp;

/// A reference to a value in a JavaScript environment.
///
/// The value stays alive until all handles to it have been dropped and
/// JavaScript no longer holds a reference to it. Cloning a `JsValue` creates
/// another handle to the same value, not a deep copy.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsError, JsEnv, js};
///
/// fn check_types(env: JsEnv) -> Result<(), JsError> {
///     let n = js!(return @{42_i32}).at(env)?;
///     assert_eq!(n.as_i32(), Some(42));
///     assert_eq!(n.as_i64(), None);
///
///     let big = js!(return @{42_i64}).at(env)?;
///     assert_eq!(big.as_i32(), None);
///     assert_eq!(big.as_i64(), Some(42));
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct JsValue {
    inner: js_imp::JsValue,
}

impl From<js_imp::JsValue> for JsValue {
    fn from(inner: js_imp::JsValue) -> Self {
        Self { inner }
    }
}

impl From<JsValue> for js_imp::JsValue {
    fn from(value: JsValue) -> Self {
        value.inner
    }
}

impl AsRef<js_imp::JsValue> for JsValue {
    fn as_ref(&self) -> &js_imp::JsValue {
        &self.inner
    }
}

impl JsValue {
    pub fn from<T: Js>(env: JsEnv, value: T) -> Result<Self, JsError> {
        crate::js!(return @{value}).at(env)
    }

    pub fn to<T: Js>(self) -> Result<T, JsError> {
        T::decode(&mut Decoder::Value(self))
    }

    /// Returns the environment to which this value belongs.
    pub fn env(&self) -> JsEnv {
        self.inner.env().into()
    }

    /// Returns the type of the JavaScript value.
    ///
    /// Unlike the JavaScript `typeof` operator, this method distinguishes
    /// `null` from objects.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, JsValueType, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// assert_eq!(js!(return null).at(env)?.type_of(), JsValueType::Null);
    /// assert_eq!(js!({}).at(env)?.type_of(), JsValueType::Object);
    /// # Ok(()) }
    /// ```
    pub fn type_of(&self) -> JsValueType {
        self.inner.type_of()
    }

    /// Returns the number as an `f64`, or `None` if the value is not a number.
    ///
    /// `NaN` and the infinities are numbers. Bigints are not.
    pub fn as_f64(&self) -> Option<f64> {
        self.inner.as_f64()
    }

    /// Returns the number rounded to `f32`, or `None` if it is not a number.
    ///
    /// This uses the same conversion as `as f32`. A finite number can round
    /// to positive or negative infinity.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let n = js!(return @{f64::MAX}).at(env)?;
    /// assert_eq!(n.as_f32(), Some(f32::INFINITY));
    /// # Ok(()) }
    /// ```
    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|value| value as f32)
    }

    /// Returns the bigint as an `i128`, or `None` if the value is not a
    /// bigint or is outside the range of `i128`.
    pub fn as_i128(&self) -> Option<i128> {
        self.inner.as_i128()
    }

    /// Returns the bigint as a `u128`, or `None` if the value is not a
    /// bigint or is outside the range of `u128`.
    pub fn as_u128(&self) -> Option<u128> {
        self.inner.as_u128()
    }

    /// Returns the bigint as an `i64`, or `None` if the value is not a
    /// bigint or is outside the range of `i64`.
    pub fn as_i64(&self) -> Option<i64> {
        self.inner.as_i64()
    }

    /// Returns the bigint as a `u64`, or `None` if the value is not a
    /// bigint or is outside the range of `u64`.
    pub fn as_u64(&self) -> Option<u64> {
        self.inner.as_u64()
    }

    /// Returns the bigint as a `usize`, or `None` if the value is not a
    /// bigint or does not fit in a `usize` on this target.
    pub fn as_usize(&self) -> Option<usize> {
        self.as_u64()?.try_into().ok()
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as an `i16`, and `None` otherwise.
    pub fn as_i16(&self) -> Option<i16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i16::MIN as f64
            && value <= i16::MAX as f64)
            .then_some(value as i16)
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as an `i32`, and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// assert_eq!(js!(return -2).at(env)?.as_i32(), Some(-2));
    /// assert_eq!(js!(return 2.5).at(env)?.as_i32(), None);
    /// assert_eq!(js!(return "2").at(env)?.as_i32(), None);
    /// # Ok(()) }
    /// ```
    pub fn as_i32(&self) -> Option<i32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i32::MIN as f64
            && value <= i32::MAX as f64)
            .then_some(value as i32)
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as a `u16`, and `None` otherwise.
    pub fn as_u16(&self) -> Option<u16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u16::MIN as f64
            && value <= u16::MAX as f64)
            .then_some(value as u16)
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as a `u32`, and `None` otherwise.
    pub fn as_u32(&self) -> Option<u32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u32::MIN as f64
            && value <= u32::MAX as f64)
            .then_some(value as u32)
    }

    /// Returns the boolean, or `None` if the value is not a boolean.
    ///
    /// This does not test the truthiness of the value. For example, the
    /// number `0` yields `None`, not `Some(false)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// assert_eq!(js!(return false).at(env)?.as_bool(), Some(false));
    /// assert_eq!(js!(return 0).at(env)?.as_bool(), None);
    /// # Ok(()) }
    /// ```
    pub fn as_bool(&self) -> Option<bool> {
        self.inner.as_bool()
    }

    /// Copies a JavaScript string into a new [`String`].
    ///
    /// Returns `None` for other values without invoking JavaScript's
    /// `toString` method. Unpaired UTF-16 surrogates are replaced with
    /// [`char::REPLACEMENT_CHARACTER`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsError, JsEnv, js};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// assert_eq!(js!(return "42").at(env)?.to_string(), Some("42".into()));
    /// assert_eq!(js!(return 42).at(env)?.to_string(), None);
    /// # Ok(()) }
    /// ```
    pub fn to_string(&self) -> Option<String> {
        self.inner.to_string()
    }
}
