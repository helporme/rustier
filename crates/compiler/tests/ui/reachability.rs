//@ ui_associated(u32) -> JsValue
//@ ui_callback(u8) -> JsValue
//@ ui_conditional(bool) -> JsValue
//@ ui_const(u16) -> JsValue
//@ ui_initializer(i8) -> JsValue
//@ ui_recursive(u32) -> JsValue
//@ ui_static(f32) -> JsValue
use rustier::{Js, JsEnv, JsError, js};

type Callback = fn(JsEnv) -> Result<(), JsError>;

const INDIRECT: Callback = from_const::<u16>;
static CALLBACKS: [Callback; 3] = [from_static, INDIRECT, |env| {
    js!(ui_initializer(@{-1i8})).at(env)
}];
static UNUSED: Callback = unused;
const UNUSED_CLOSURE: Callback = |env| js!(ui_dead_closure()).at(env);

fn from_static(env: JsEnv) -> Result<(), JsError> {
    js!(ui_static(@{1.5f32})).at(env)
}

fn from_const<T: Js + Default>(env: JsEnv) -> Result<(), JsError> {
    js!(ui_const(@{T::default()})).at(env)
}

fn callback(env: JsEnv) -> Result<(), JsError> {
    js!(ui_callback(@{1u8})).at(env)
}

fn visit(env: JsEnv, n: u32) -> Result<(), JsError> {
    if n > 0 {
        visit(env, n - 1)?;
        js!(ui_recursive(@{n})).at(env)?;
    }
    Ok(())
}

fn unused(env: JsEnv) -> Result<(), JsError> {
    js!(ui_dead()).at(env)
}

#[cfg(any())]
fn disabled(env: JsEnv) -> Result<(), JsError> {
    js!(ui_disabled()).at(env)
}

fn entry(env: JsEnv) -> Result<(), JsError> {
    for callback in CALLBACKS {
        callback(env)?;
    }
    ui_dependency::run::<u32>(env)?;

    let f: fn(JsEnv) -> _ = callback;
    f(env)?;
    let run = || js!(ui_conditional(@{true})).at(env);
    if cfg!(debug_assertions) {
        run()?;
    }
    visit(env, 2)
}
