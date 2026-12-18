//@ ui_impl(i16) -> JsValue
//@ ui_inherent(u8) -> JsValue
//@ ui_trait(f32) -> JsValue
use rustier::{Js, JsEnv, JsError, js};

struct Container<T>(T);

impl<T: Js> Container<T> {
    fn send(self, env: JsEnv) -> Result<(), JsError> {
        js!(ui_inherent(@{self.0})).at(env)
    }

    fn unused(self, env: JsEnv) -> Result<(), JsError> {
        js!(ui_unused(@{self.0})).at(env)
    }
}

trait SendValue: Sized {
    type Item: Js;

    fn send(self, env: JsEnv) -> Result<(), JsError>;

    fn send_item(env: JsEnv, item: Self::Item) -> Result<(), JsError> {
        js!(ui_trait(@{item})).at(env)
    }
}

impl<T: Js> SendValue for Container<T> {
    type Item = f32;

    fn send(self, env: JsEnv) -> Result<(), JsError> {
        js!(ui_impl(@{self.0})).at(env)
    }
}

fn dispatch<T: SendValue>(env: JsEnv, value: T) -> Result<(), JsError> {
    value.send(env)
}

fn entry(env: JsEnv) -> Result<(), JsError> {
    Container(1u8).send(env)?;
    dispatch(env, Container(1i16))?;
    Container::<u8>::send_item(env, 1.0)
}
