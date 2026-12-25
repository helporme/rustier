use crate::{Decoder, Js, JsEnv, JsError};
pub use rustier_sys::JsValueType;
use rustier_sys::js as js_imp;

macro_rules! exact_integer {
    ($ty:ty) => {
        |n: f64| {
            let value = n as $ty;
            (f64::from(value) == n).then_some(value)
        }
    };
}
pub(crate) use exact_integer;

/// A JavaScript value borrowed for the duration of a synchronous call.
/// Copying it does not retain the value. Use [`Self::retain`] to keep it.
#[derive(Debug, Clone, Copy)]
pub struct JsValue<'scope> {
    #[cfg(not(target_family = "wasm"))]
    pub(crate) inner: rustier_sys::abi::LocalValue<'scope>,
    #[cfg(target_family = "wasm")]
    pub(crate) inner: &'scope js_imp::JsValue,
}

impl<'scope> JsValue<'scope> {
    #[doc(hidden)]
    pub fn as_raw(self) -> crate::abi::Slot {
        self.inner.as_raw()
    }

    #[doc(hidden)]
    #[cfg(not(target_family = "wasm"))]
    pub fn from_local(inner: rustier_sys::abi::LocalValue<'scope>) -> Self {
        Self { inner }
    }

    #[doc(hidden)]
    #[cfg(target_family = "wasm")]
    pub fn from_local(inner: &'scope js_imp::JsValue) -> Self {
        Self { inner }
    }

    pub fn retain(self) -> JsRef {
        #[cfg(not(target_family = "wasm"))]
        return self.inner.own().into();
        #[cfg(target_family = "wasm")]
        return self.inner.clone().into();
    }

    pub fn env(self) -> JsEnv {
        #[cfg(not(target_family = "wasm"))]
        return self.inner.environment().into();
        #[cfg(target_family = "wasm")]
        return self.inner.env().into();
    }

    pub fn to<T: Js>(self) -> Result<T, JsError> {
        #[cfg(not(target_family = "wasm"))]
        return crate::convert::FromLocal::from_local(self.inner);
        #[cfg(target_family = "wasm")]
        return self.retain().to();
    }

    pub fn type_of(self) -> JsValueType {
        self.inner.type_of()
    }

    pub fn to_string(self) -> Option<String> {
        #[cfg(not(target_family = "wasm"))]
        return self.inner.string();
        #[cfg(target_family = "wasm")]
        return self.inner.to_string();
    }

    pub fn as_f64(self) -> Option<f64> {
        self.inner.as_f64()
    }
    pub fn as_f32(self) -> Option<f32> {
        self.as_f64().map(|n| n as f32)
    }
    pub fn as_i16(self) -> Option<i16> {
        self.as_f64().and_then(exact_integer!(i16))
    }
    pub fn as_i32(self) -> Option<i32> {
        self.as_f64().and_then(exact_integer!(i32))
    }
    pub fn as_u16(self) -> Option<u16> {
        self.as_f64().and_then(exact_integer!(u16))
    }
    pub fn as_u32(self) -> Option<u32> {
        self.as_f64().and_then(exact_integer!(u32))
    }
    pub fn as_bool(self) -> Option<bool> {
        self.inner.as_bool()
    }
    pub fn as_i64(self) -> Option<i64> {
        self.inner.as_i64()
    }
    pub fn as_u64(self) -> Option<u64> {
        self.inner.as_u64()
    }
    pub fn as_i128(self) -> Option<i128> {
        self.inner.as_i128()
    }
    pub fn as_u128(self) -> Option<u128> {
        self.inner.as_u128()
    }
    pub fn as_usize(self) -> Option<usize> {
        self.as_u64()?.try_into().ok()
    }
}

/// An owned handle to a JavaScript value.
///
/// Cloning a `JsRef` creates another handle to the same value. It does
/// not copy the object. A handle keeps the value alive but does not keep
/// its [environment](Self::env) alive.
///
/// Use [`from`](Self::from) and [`to`](Self::to) to convert values.
/// To inspect a primitive without consuming the handle, use an accessor
/// such as [`as_i32`](Self::as_i32). These methods do not coerce types:
/// a JavaScript number and a bigint are distinct even for small integers.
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
pub struct JsRef {
    inner: js_imp::JsValue,
}

impl From<js_imp::JsValue> for JsRef {
    fn from(inner: js_imp::JsValue) -> Self {
        Self { inner }
    }
}

impl From<JsRef> for js_imp::JsValue {
    fn from(value: JsRef) -> Self {
        value.inner
    }
}

impl AsRef<js_imp::JsValue> for JsRef {
    fn as_ref(&self) -> &js_imp::JsValue {
        &self.inner
    }
}

pub(crate) trait IntoValue: Js {
    fn into_value(self, env: JsEnv) -> Result<JsRef, JsError>;
}

impl<T: Js> IntoValue for T {
    default fn into_value(self, env: JsEnv) -> Result<JsRef, JsError> {
        crate::js!(return @{self}).at(env)
    }
}

impl JsRef {
    pub fn with_value<R>(&self, f: impl FnOnce(JsValue<'_>) -> R) -> R {
        #[cfg(not(target_family = "wasm"))]
        return rustier_sys::abi::LocalValue::with(&self.inner, |inner| f(JsValue { inner }));
        #[cfg(target_family = "wasm")]
        return f(JsValue { inner: &self.inner });
    }

    /// Converts `value` to its [JavaScript representation](Js) in `env`.
    ///
    /// # Errors
    ///
    /// Returns an error if conversion fails, for example if `value`
    /// contains a handle from another environment.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, JsError, JsRef};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let value = JsRef::from(env, 42_u32)?;
    /// assert_eq!(value.as_f64(), Some(42.0));
    /// # Ok(()) }
    /// ```
    pub fn from<T: Js>(env: JsEnv, value: T) -> Result<Self, JsError> {
        value.into_value(env)
    }

    /// Converts this value to `T`, consuming the handle.
    ///
    /// Use `value.clone().to()` to keep the original handle, including
    /// when conversion fails. See [`Js`] for the supported conversions.
    ///
    /// # Errors
    ///
    /// Returns an error if the value does not match `T` or if reading
    /// a property throws a JavaScript exception.
    ///
    /// # Examples
    ///
    /// ```
    /// # use rustier_js::{JsEnv, JsError, JsRef};
    /// # fn example(env: JsEnv) -> Result<(), JsError> {
    /// let point = JsRef::from(env, vec![3_i32, 4])?;
    /// assert!(point.clone().to::<[i32; 3]>().is_err());
    /// let [x, y]: [i32; 2] = point.to()?;
    /// assert_eq!(x + y, 7);
    /// # Ok(()) }
    /// ```
    pub fn to<T: Js>(self) -> Result<T, JsError> {
        T::decode(&mut Decoder::value(self))
    }

    /// Returns the environment to which this value belongs.
    pub fn env(&self) -> JsEnv {
        self.inner.env().into()
    }

    /// Returns the [JavaScript type](JsValueType) of this value.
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
    /// to positive or negative infinity. Use `value.to::<f32>()` to
    /// reject finite numbers that overflow instead.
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
        self.as_f64().and_then(exact_integer!(i16))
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
        self.as_f64().and_then(exact_integer!(i32))
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as a `u16`, and `None` otherwise.
    pub fn as_u16(&self) -> Option<u16> {
        self.as_f64().and_then(exact_integer!(u16))
    }

    /// Returns `Some(n)` if the value is a number exactly representable
    /// as a `u32`, and `None` otherwise.
    pub fn as_u32(&self) -> Option<u32> {
        self.as_f64().and_then(exact_integer!(u32))
    }

    /// Returns the boolean, or `None` if the value is not a boolean.
    ///
    /// This does not test JavaScript truthiness.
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
