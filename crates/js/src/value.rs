use crate::JsEnv;
pub use rustier_sys::JsValueType;
use rustier_sys::js as js_imp;

mod sealed {
    pub trait Integer {}
}

/// An integer that can be represented exactly as a JavaScript BigInt.
pub trait JsBigInt: sealed::Integer {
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

/// An owned handle to a JavaScript value.
///
/// The value behind the handle may be garbage-collected once no handles or
/// other JavaScript references keep it alive.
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
    /// Creates a JavaScript number.
    pub fn number(env: JsEnv, value: impl Into<f64>) -> Self {
        js_imp::JsValue::number(env.into(), value.into()).into()
    }

    /// Creates a JavaScript BigInt without converting through a floating-point number.
    pub fn bigint(env: JsEnv, value: impl JsBigInt) -> Self {
        value.into_bigint(env)
    }

    /// Creates a JavaScript string containing `value`.
    pub fn string(env: JsEnv, value: impl AsRef<str>) -> Self {
        js_imp::JsValue::string(env.into(), value.as_ref()).into()
    }

    /// Creates a unique JavaScript symbol with an optional description.
    pub fn symbol(env: JsEnv, description: Option<&str>) -> Self {
        js_imp::JsValue::symbol(env.into(), description).into()
    }

    /// Creates a JavaScript boolean.
    pub fn boolean(env: JsEnv, value: bool) -> Self {
        js_imp::JsValue::boolean(env.into(), value).into()
    }

    /// Returns the JavaScript `null` value.
    pub fn null(env: JsEnv) -> Self {
        js_imp::JsValue::null(env.into()).into()
    }

    /// Returns the JavaScript `undefined` value.
    pub fn undefined(env: JsEnv) -> Self {
        js_imp::JsValue::undefined(env.into()).into()
    }

    /// Creates an empty JavaScript object.
    pub fn object(env: JsEnv) -> Self {
        js_imp::JsValue::object(env.into()).into()
    }

    /// The environment this value belongs to.
    pub fn env(&self) -> JsEnv {
        self.inner.env().into()
    }

    /// The type of this value without converting it.
    pub fn type_of(&self) -> JsValueType {
        self.inner.type_of()
    }

    /// The number, or `None` if this is not a JavaScript number.
    pub fn as_f64(&self) -> Option<f64> {
        self.inner.as_f64()
    }

    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|value| value as f32)
    }

    pub fn as_i128(&self) -> Option<i128> {
        self.inner.as_i128()
    }

    pub fn as_u128(&self) -> Option<u128> {
        self.inner.as_u128()
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.inner.as_i64()
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.inner.as_u64()
    }

    pub fn as_usize(&self) -> Option<usize> {
        self.as_u64()?.try_into().ok()
    }

    pub fn as_i16(&self) -> Option<i16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i16::MIN as f64
            && value <= i16::MAX as f64)
            .then_some(value as i16)
    }

    pub fn as_i32(&self) -> Option<i32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= i32::MIN as f64
            && value <= i32::MAX as f64)
            .then_some(value as i32)
    }

    pub fn as_u16(&self) -> Option<u16> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u16::MIN as f64
            && value <= u16::MAX as f64)
            .then_some(value as u16)
    }

    pub fn as_u32(&self) -> Option<u32> {
        let value = self.as_f64()?;
        (value.is_finite()
            && value.fract() == 0.0
            && value >= u32::MIN as f64
            && value <= u32::MAX as f64)
            .then_some(value as u32)
    }

    /// The boolean, or `None` if this is not a JavaScript boolean.
    pub fn as_bool(&self) -> Option<bool> {
        self.inner.as_bool()
    }

    /// Copies the string into a Rust [`String`], or returns `None` if this is
    /// not a JavaScript string.
    ///
    /// Note that unpaired UTF-16 surrogates are replaced with U+FFFD.
    pub fn to_string(&self) -> Option<String> {
        self.inner.to_string()
    }
}
