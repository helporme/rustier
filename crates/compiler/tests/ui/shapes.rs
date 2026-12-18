//@ ui_record({ value: Option<u16> }) -> u32
//@ ui_tuple(([i8; 3], bool)) -> JsValue
use rustier::{Js, JsEnv, JsError, js};

#[derive(Js)]
struct Record<T> {
    value: Option<T>,
}

fn read<T: Js, U: Js>(env: JsEnv, record: Record<T>) -> Result<U, JsError> {
    js!(U; ui_record(@{record}); return 1).at(env)
}

fn entry(env: JsEnv) -> Result<(), JsError> {
    let _: u32 = read(env, Record { value: Some(5u16) })?;
    js!(ui_tuple(@{([1i8, 2, 3], true)})).at(env)
}
