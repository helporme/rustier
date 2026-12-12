use super::{FromJs, Result, ToJs};
use rustier_js::{JsBuffer, JsBufferElement, JsEnv, JsValue};

impl<T: JsBufferElement> ToJs for JsBuffer<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.into_value(env)
    }
}

impl<T: JsBufferElement> ToJs for &mut JsBuffer<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.as_value(env)
    }
}

impl<T: JsBufferElement> FromJs for JsBuffer<T> {
    fn from_js(value: JsValue) -> Result<Self> {
        value.try_into()
    }
}
