use super::{FromJs, Result, ToJs};
use crate::{JsCallError, JsEnv, JsValue, JsValueType, js, sys::js as js_imp};

impl ToJs for u8 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        js!(return @{self}).at(env)
    }
}

impl FromJs for u8 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_u16()
            .and_then(|n| n.try_into().ok())
            .ok_or_else(|| JsCallError::new("expected u8"))
    }
}

impl ToJs for i8 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}

impl FromJs for i8 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_i16()
            .and_then(|n| n.try_into().ok())
            .ok_or_else(|| JsCallError::new("expected i8"))
    }
}

impl ToJs for u16 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}

impl FromJs for u16 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_u16()
            .ok_or_else(|| JsCallError::new("expected u16"))
    }
}
impl ToJs for i16 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}
impl FromJs for i16 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_i16()
            .ok_or_else(|| JsCallError::new("expected i16"))
    }
}
impl ToJs for u32 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}
impl FromJs for u32 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_u32()
            .ok_or_else(|| JsCallError::new("expected u32"))
    }
}
impl ToJs for i32 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}
impl FromJs for i32 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_i32()
            .ok_or_else(|| JsCallError::new("expected i32"))
    }
}
impl ToJs for f32 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}
impl FromJs for f32 {
    fn from_js(value: JsValue) -> Result<Self> {
        let n = value
            .as_f64()
            .ok_or_else(|| JsCallError::new("expected f32"))?;
        let rounded = n as f32;
        if n.is_finite() && !rounded.is_finite() {
            return Err(JsCallError::new("number outside f32 range"));
        }
        Ok(rounded)
    }
}
impl ToJs for f64 {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::number(env, self))
    }
}
impl FromJs for f64 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_f64()
            .ok_or_else(|| JsCallError::new("expected f64"))
    }
}
macro_rules! bigint_conversions {
    ($($ty:ty => $new:ident($wire:ty), |$v:ident| $read:expr;)+) => {$(
        impl ToJs for $ty {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                Ok(JsValue { inner: js_imp::JsValue::$new(env.inner, self as $wire) })
            }
        }
        impl FromJs for $ty {
            fn from_js($v: JsValue) -> Result<Self> {
                ($read).ok_or_else(|| JsCallError::new(concat!("expected ", stringify!($ty))))
            }
        }
    )+};
}
bigint_conversions! {
    u64 => u64(u64), |v| v.as_u64();
    i64 => i64(i64), |v| v.as_i64();
    u128 => u128(u128), |v| v.as_u128();
    i128 => i128(i128), |v| v.as_i128();
    usize => u64(u64), |v| v.as_usize();
    isize => i64(i64), |v| v.as_i64().and_then(|n| isize::try_from(n).ok());
}
impl ToJs for bool {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::boolean(env, self))
    }
}
impl FromJs for bool {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_bool()
            .ok_or_else(|| JsCallError::new("expected bool"))
    }
}
impl ToJs for String {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::string(env, self))
    }
}
impl FromJs for String {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .to_string()
            .ok_or_else(|| JsCallError::new("expected String"))
    }
}
impl ToJs for char {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::string(env, self.encode_utf8(&mut [0; 4])))
    }
}
impl FromJs for char {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .to_string()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| JsCallError::new("expected char"))
    }
}
impl ToJs for () {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::undefined(env))
    }
}
impl FromJs for () {
    fn from_js(value: JsValue) -> Result<Self> {
        matches!(value.type_of(), JsValueType::Undefined | JsValueType::Null)
            .then_some(())
            .ok_or_else(|| JsCallError::new("expected null or undefined"))
    }
}

impl ToJs for &str {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(JsValue::string(env, self))
    }
}
