//! Conversions between Rust values and JavaScript data.

mod collections;

#[doc(hidden)]
pub use crate::js_call::write_handle;
use crate::{
    JsCallError, JsEnv, JsValue, RsValueHandle, js, js::JsValueType, transport::JsValueHandle,
};
pub use collections::{array, check_length};

type Result<T> = std::result::Result<T, JsCallError>;

/// Converts an owned Rust value into a JavaScript value.
///
/// Use `#[derive(ToJs)]` to automatically implement for structs and enums.
///
/// ```
/// # use rustier_runtime as rustier;
/// use rustier::{JsCallError, JsEnv, JsValue, ToJs};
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
/// # use rustier_runtime as rustier;
/// use rustier::{FromJs, JsCallError, JsValue};
///
/// // Accepts [3, 4], but not [3, 4.5] or an array of a different length.
/// fn coordinates(value: JsValue) -> Result<[i32; 2], JsCallError> {
///     <[i32; 2]>::from_js(value)
/// }
/// ```
pub trait FromJs: Sized {
    fn from_js(value: JsValue) -> Result<Self>;
}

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
                Ok(JsValueHandle::$new(env.into(), self as $wire).into())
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

// Missing and explicitly undefined are distinct for required fields such as JsValue.
trait MissingField: Sized {
    fn missing(key: &str) -> Result<Self>;
}

impl<T> MissingField for T {
    default fn missing(key: &str) -> Result<Self> {
        Err(JsCallError::new(format!("missing required field `{key}`")))
    }
}
impl<T> MissingField for Option<T> {
    fn missing(_: &str) -> Result<Self> {
        Ok(None)
    }
}

#[doc(hidden)]
pub fn read_field<T: FromJs>(object: &JsValue, key: &str) -> Result<T> {
    match own_field(object, key)? {
        Some(value) => T::from_js(value),
        None => T::missing(key),
    }
}

#[doc(hidden)]
pub fn read_handle<T: 'static>(object: &JsValue, key: &str) -> Result<T> {
    let field = own_field(object, key)?
        .ok_or_else(|| JsCallError::new(format!("missing required field `{key}`")))?;
    let handle = RsValueHandle::<T>::from_js(field).map_err(|_| {
        JsCallError::new(format!(
            "expected Rust handle for `{}` in field `{key}`",
            std::any::type_name::<T>()
        ))
    })?;
    handle.take().ok_or_else(|| {
        JsCallError::new(format!("handle in field `{key}` was moved or is borrowed"))
    })
}

#[doc(hidden)]
pub fn check_object(value: &JsValue) -> Result<()> {
    if value.type_of() != JsValueType::Object {
        return Err(JsCallError::new("expected an object"));
    }
    Ok(())
}

#[doc(hidden)]
pub fn own_field(object: &JsValue, key: &str) -> Result<Option<JsValue>> {
    let descriptor =
        js!(return Object.getOwnPropertyDescriptor(@{object.clone()}, @{key.to_owned()}))
            .at(object.env())?;
    if descriptor.type_of() == JsValueType::Undefined {
        return Ok(None);
    }

    let value = js!(
        const d = @{descriptor};
        return Object.hasOwn(d, "value") ? d.value
            : d.get === undefined ? undefined : Reflect.apply(d.get, @{object.clone()}, []);
    )
    .at(object.env())?;
    Ok(Some(value))
}

#[doc(hidden)]
pub fn put(object: &JsValue, key: &str, value: JsValue) -> Result<()> {
    js!(Object.defineProperty(@{object.clone()}, @{key.to_owned()}, {
        __proto__: null, value: @{value}, writable: true, enumerable: true, configurable: true
    }))
    .at(object.env())
}
