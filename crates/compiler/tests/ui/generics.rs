//@ ui_dependency(Vec<u32>) -> JsValue
//@ ui_generic(f64) -> JsValue
//@ ui_generic(u32) -> JsValue
//@ ui_pair(u16, bool) -> JsValue
use rustier::{Js, JsEnv, JsError, js};

fn emit<T: Js>(env: JsEnv, value: T) -> Result<(), JsError> {
    js!(ui_generic(@{value})).at(env)
}

fn forward<T: Js>(env: JsEnv, value: T) -> Result<(), JsError> {
    emit(env, value)
}

fn pair<T: Js, const N: usize>(env: JsEnv, values: [T; N]) -> Result<(), JsError> {
    let value = values.into_iter().next().unwrap();
    js!(ui_pair(@{value}, @{N > 1})).at(env)
}

fn entry(env: JsEnv) -> Result<(), JsError> {
    type Count = u32;
    forward::<Count>(env, 1)?;
    ui_dependency::send(env, vec![1u32, 2])?;
    forward(env, 2.5f64)?;
    emit(env, 2u32)?;
    pair(env, [1u16, 2])
}
