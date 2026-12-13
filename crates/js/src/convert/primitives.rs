use super::{FromJs, Result, ToJs};
use crate::{JsEnv, JsError, JsValue, JsValueType};
use rustier_sys::JsValue as SysValue;

macro_rules! to_js {
    ($method:ident; $($ty:ty),+ $(,)?) => {$(
        impl ToJs for $ty {
            fn to_js(self, env: JsEnv) -> Result<JsValue> {
                Ok(SysValue::$method(env.into(), self.into()).into())
            }
        }
    )+};
}

to_js!(number; u8, i8, u16, i16, u32, i32, f32, f64);
to_js!(u64; u64);
to_js!(i64; i64);
to_js!(u128; u128);
to_js!(i128; i128);
to_js!(boolean; bool);

impl ToJs for () {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(SysValue::undefined(env.into()).into())
    }
}

impl ToJs for usize {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        (self as u64).to_js(env)
    }
}

impl ToJs for isize {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        (self as i64).to_js(env)
    }
}

impl ToJs for char {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.to_string().to_js(env)
    }
}

impl ToJs for &str {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        Ok(SysValue::string(env.into(), self).into())
    }
}

impl ToJs for String {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.as_str().to_js(env)
    }
}

impl FromJs for u8 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_u16()
            .and_then(|n| n.try_into().ok())
            .ok_or_else(|| JsError::new("expected u8"))
    }
}

impl FromJs for i8 {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .as_i16()
            .and_then(|n| n.try_into().ok())
            .ok_or_else(|| JsError::new("expected i8"))
    }
}

impl FromJs for u16 {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_u16().ok_or_else(|| JsError::new("expected u16"))
    }
}

impl FromJs for i16 {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_i16().ok_or_else(|| JsError::new("expected i16"))
    }
}

impl FromJs for u32 {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_u32().ok_or_else(|| JsError::new("expected u32"))
    }
}

impl FromJs for i32 {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_i32().ok_or_else(|| JsError::new("expected i32"))
    }
}

impl FromJs for f32 {
    fn from_js(value: JsValue) -> Result<Self> {
        let n = value.as_f64().ok_or_else(|| JsError::new("expected f32"))?;
        let rounded = n as f32;
        if n.is_finite() && !rounded.is_finite() {
            return Err(JsError::new("number outside f32 range"));
        }
        Ok(rounded)
    }
}

impl FromJs for f64 {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_f64().ok_or_else(|| JsError::new("expected f64"))
    }
}

macro_rules! from_bigint {
    ($($ty:ty => |$v:ident| $read:expr;)+) => {$(
        impl FromJs for $ty {
            fn from_js($v: JsValue) -> Result<Self> {
                ($read).ok_or_else(|| JsError::new(concat!("expected ", stringify!($ty))))
            }
        }
    )+};
}

from_bigint! {
    u64 => |v| v.as_u64();
    i64 => |v| v.as_i64();
    u128 => |v| v.as_u128();
    i128 => |v| v.as_i128();
    usize => |v| v.as_usize();
    isize => |v| v.as_i64().and_then(|n| isize::try_from(n).ok());
}

impl FromJs for bool {
    fn from_js(value: JsValue) -> Result<Self> {
        value.as_bool().ok_or_else(|| JsError::new("expected bool"))
    }
}

impl FromJs for String {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .to_string()
            .ok_or_else(|| JsError::new("expected String"))
    }
}

impl FromJs for char {
    fn from_js(value: JsValue) -> Result<Self> {
        value
            .to_string()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| JsError::new("expected char"))
    }
}

impl FromJs for () {
    fn from_js(value: JsValue) -> Result<Self> {
        matches!(value.type_of(), JsValueType::Undefined | JsValueType::Null)
            .then_some(())
            .ok_or_else(|| JsError::new("expected null or undefined"))
    }
}
