use super::{FromJs, Result, ToJs};
use rustier_js::{JsEnv, JsValue, RsValueHandle};

impl<T: 'static> FromJs for RsValueHandle<T> {
    fn from_js(value: JsValue) -> Result<Self> {
        value.try_into()
    }
}

impl<T: 'static> ToJs for RsValueHandle<T> {
    fn to_js(self, env: JsEnv) -> Result<JsValue> {
        self.into_value(env)
    }
}
