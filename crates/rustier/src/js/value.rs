use crate::{FromJs, JsBuffer, JsBufferElement, JsEnv, RsValueHandle, sys::js as js_imp};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u32)]
pub enum JsValueType {
    String = 0,
    Number = 1,
    Bigint = 2,
    Boolean = 3,
    Symbol = 4,
    Undefined = 5,
    Null = 6,
    Object = 7,
    Function = 8,
}

/// An owned handle to a JavaScript value.
///
/// The value behind the handle may be garbage-collected once no handles or
/// other JavaScript references keep it alive.
#[derive(Debug, Clone)]
pub struct JsValue {
    pub(crate) inner: js_imp::JsValue,
}

impl JsValue {
    /// Creates a JavaScript number.
    pub fn number(env: JsEnv, value: impl Into<f64>) -> Self {
        Self {
            inner: js_imp::JsValue::number(env.inner, value.into()),
        }
    }

    /// Creates a JavaScript string containing `value`.
    pub fn string(env: JsEnv, value: impl AsRef<str>) -> Self {
        Self {
            inner: js_imp::JsValue::string(env.inner, value.as_ref()),
        }
    }

    /// Creates a unique JavaScript symbol with an optional description.
    pub fn symbol(env: JsEnv, description: Option<&str>) -> Self {
        Self {
            inner: js_imp::JsValue::symbol(env.inner, description),
        }
    }

    /// Creates a JavaScript boolean.
    pub fn boolean(env: JsEnv, value: bool) -> Self {
        Self {
            inner: js_imp::JsValue::boolean(env.inner, value),
        }
    }

    /// Returns the JavaScript `null` value.
    pub fn null(env: JsEnv) -> Self {
        Self {
            inner: js_imp::JsValue::null(env.inner),
        }
    }

    /// Returns the JavaScript `undefined` value.
    pub fn undefined(env: JsEnv) -> Self {
        Self {
            inner: js_imp::JsValue::undefined(env.inner),
        }
    }

    /// Creates an empty JavaScript object.
    pub fn object(env: JsEnv) -> Self {
        Self {
            inner: js_imp::JsValue::object(env.inner),
        }
    }

    /// The environment this value belongs to.
    pub fn env(&self) -> JsEnv {
        JsEnv {
            inner: self.inner.env(),
        }
    }

    /// Returns a handle to a live Rustier buffer of the requested
    /// element type, without copying its contents.
    pub fn as_buffer<T: JsBufferElement>(&self) -> Option<JsBuffer<T>> {
        JsBuffer::from_js(self.clone()).ok()
    }

    /// Returns a typed owner of a Rustier handle from this bridge.
    /// A move or a conflicting borrow can still prevent access to its value.
    pub fn as_rust_handle<T: 'static>(&self) -> Option<RsValueHandle<T>> {
        RsValueHandle::from_js(self.clone()).ok()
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
