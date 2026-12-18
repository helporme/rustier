use rustier::{Js, JsEnv, JsError, js};

pub fn send<T: Js>(env: JsEnv, value: T) -> Result<(), JsError> {
    js!(ui_dependency(@{value})).at(env)
}

pub fn never_called(env: JsEnv) -> Result<(), JsError> {
    js!(ui_not_reachable()).at(env)
}

pub trait Source {
    const CALL: fn(JsEnv) -> Result<(), JsError>;
}

impl Source for u32 {
    const CALL: fn(JsEnv) -> Result<(), JsError> = |env| js!(ui_associated(@{42u32})).at(env);
}

pub fn run<T: Source>(env: JsEnv) -> Result<(), JsError> {
    T::CALL(env)
}
