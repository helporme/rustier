use crate::JsEnv;
pub use rustier_sys::JsValueType;
use rustier_sys::js as js_imp;

mod sealed {
    pub trait Integer {}
}

/// An integer accepted by [`JsValue::bigint`].
///
/// This trait is implemented for `i64`, `u64`, `i128` and `u128`. It cannot
/// be implemented for other types.
pub trait JsBigInt: sealed::Integer {
    /// Converts `self` to a JavaScript bigint without loss of precision.
    fn into_bigint(self, env: JsEnv) -> JsValue;
}

macro_rules! bigint {
    ($($ty:ident),*) => {$(
        impl sealed::Integer for $ty {}
        impl JsBigInt for $ty {
            fn into_bigint(self, env: JsEnv) -> JsValue {
                js_imp::JsValue::$ty(env.into(), self).into()
            }
        }
    )*};
}

bigint!(i64, u64, i128, u128);

/// A reference to a value in a JavaScript environment.
///
/// The value stays alive until all handles to it have been dropped and
/// JavaScript no longer holds a reference to it. Cloning a `JsValue` creates
/// another handle to the same value, not a deep copy.
///
/// The `as_*` methods test the type of the value without coercing it.
/// In particular, [`as_i32`](Self::as_i32) reads a JavaScript number, while
/// [`as_i64`](Self::as_i64) reads a bigint.
///
/// # Examples
///
/// ```
/// # use rustier_js as rustier;
/// use rustier::{JsEnv, JsValue};
///
/// fn check_types(env: JsEnv) {
///     let n = JsValue::number(env, 42);
///     assert_eq!(n.as_i32(), Some(42));
///     assert_eq!(n.as_i64(), None);
///
///     let big = JsValue::bigint(env, 42_i64);
///     assert_eq!(big.as_i32(), None);
///     assert_eq!(big.as_i64(), Some(42));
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
    /// Creates a JavaScript number from a value convertible to `f64`.
    ///
    /// To represent a 64-bit or 128-bit integer exactly, use
    /// [`bigint`](Self::bigint) instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// let n = JsValue::number(env, 1.5);
    /// assert_eq!(n.as_f64(), Some(1.5));
    /// assert_eq!(n.as_i32(), None);
    /// # }
    /// ```
    pub fn number(env: JsEnv, value: impl Into<f64>) -> Self {
        js_imp::JsValue::number(env.into(), value.into()).into()
    }

    /// Creates a JavaScript bigint with the exact value of the given integer.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// let n = JsValue::bigint(env, u128::MAX);
    /// assert_eq!(n.as_u128(), Some(u128::MAX));
    /// assert_eq!(n.as_i128(), None);
    /// # }
    /// ```
    pub fn bigint(env: JsEnv, value: impl JsBigInt) -> Self {
        value.into_bigint(env)
    }

    /// Copies the contents of `value` into a JavaScript string.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// let s = JsValue::string(env, "café");
    /// assert_eq!(s.to_string().as_deref(), Some("café"));
    /// # }
    /// ```
    pub fn string(env: JsEnv, value: impl AsRef<str>) -> Self {
        js_imp::JsValue::string(env.into(), value.as_ref()).into()
    }

    /// Creates a new JavaScript symbol with the given description.
    ///
    /// Two calls with the same description produce distinct symbols. Passing
    /// `None` creates a symbol without a description, as in `Symbol()`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsCallError, JsEnv, JsValue, js};
    /// # fn example(env: JsEnv) -> Result<(), JsCallError> {
    /// let a = JsValue::symbol(env, Some("key"));
    /// let b = JsValue::symbol(env, Some("key"));
    /// let equal = js!(return @{a} === @{b}).at(env)?;
    /// assert_eq!(equal.as_bool(), Some(false));
    /// # Ok(()) }
    /// ```
    pub fn symbol(env: JsEnv, description: Option<&str>) -> Self {
        js_imp::JsValue::symbol(env.into(), description).into()
    }

    /// Returns the JavaScript boolean corresponding to `value`.
    pub fn boolean(env: JsEnv, value: bool) -> Self {
        js_imp::JsValue::boolean(env.into(), value).into()
    }

    /// Returns `null` in the given environment.
    ///
    /// This is distinct from [`undefined`](Self::undefined).
    pub fn null(env: JsEnv) -> Self {
        js_imp::JsValue::null(env.into()).into()
    }

    /// Returns `undefined` in the given environment.
    pub fn undefined(env: JsEnv) -> Self {
        js_imp::JsValue::undefined(env.into()).into()
    }

    /// Creates a new, empty JavaScript object, as with the literal `{}`.
    pub fn object(env: JsEnv) -> Self {
        js_imp::JsValue::object(env.into()).into()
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
    /// # use rustier_js::{JsEnv, JsValue, JsValueType};
    /// # fn example(env: JsEnv) {
    /// assert_eq!(JsValue::null(env).type_of(), JsValueType::Null);
    /// assert_eq!(JsValue::object(env).type_of(), JsValueType::Object);
    /// # }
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
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// let n = JsValue::number(env, f64::MAX);
    /// assert_eq!(n.as_f32(), Some(f32::INFINITY));
    /// # }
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
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// assert_eq!(JsValue::number(env, -2).as_i32(), Some(-2));
    /// assert_eq!(JsValue::number(env, 2.5).as_i32(), None);
    /// assert_eq!(JsValue::string(env, "2").as_i32(), None);
    /// # }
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
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// assert_eq!(JsValue::boolean(env, false).as_bool(), Some(false));
    /// assert_eq!(JsValue::number(env, 0).as_bool(), None);
    /// # }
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
    /// # use rustier_js::{JsEnv, JsValue};
    /// # fn example(env: JsEnv) {
    /// assert_eq!(JsValue::string(env, "42").to_string(), Some("42".into()));
    /// assert_eq!(JsValue::number(env, 42).to_string(), None);
    /// # }
    /// ```
    pub fn to_string(&self) -> Option<String> {
        self.inner.to_string()
    }
}
