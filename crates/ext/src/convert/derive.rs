pub use super::collections::{array, check_length, object};
use super::{FromJs, Result};
use rustier_js::{JsCallError, JsEnv, JsValue, JsValueType, RsValueHandle, js};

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
pub fn write_handle<T: 'static>(value: T, env: JsEnv) -> Result<JsValue> {
    RsValueHandle::new(value).into_value(env)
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
