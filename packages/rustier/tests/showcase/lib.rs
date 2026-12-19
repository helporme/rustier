// Compile the same functions three times, changing only the binding generator.
#[cfg(feature = "node")]
use napi_derive::napi as export;
#[cfg(feature = "neon")]
use neon::export;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen as export;

#[export]
pub fn noop() {}

#[export]
pub fn constant() -> f64 {
    42.
}

#[export]
pub fn invert(value: bool) -> bool {
    !value
}

#[cfg(feature = "node")]
#[export]
pub fn rotate(value: napi::bindgen_prelude::BigInt) -> u64 {
    value.get_u64().1.rotate_left(1)
}

#[cfg(feature = "neon")]
#[export]
pub fn rotate<'a>(
    cx: &mut neon::context::FunctionContext<'a>,
    value: neon::handle::Handle<'a, neon::types::JsBigInt>,
) -> neon::handle::Handle<'a, neon::types::JsBigInt> {
    let bits = value.to_u64(cx).unwrap();
    neon::types::JsBigInt::from_u64(cx, bits.rotate_left(1))
}

#[cfg(target_arch = "wasm32")]
#[export]
pub fn rotate(value: u64) -> u64 {
    value.rotate_left(1)
}

#[export]
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

#[export]
pub fn dot(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64) -> f64 {
    a * e + b * f + c * g + d * h
}

#[export]
pub fn echo(text: String) -> String {
    text
}

#[export]
pub fn bytes(text: String) -> f64 {
    text.len() as f64
}

#[export]
pub fn words(text: String) -> f64 {
    text.split_whitespace().count() as f64
}

#[export]
pub fn uppercase(text: String) -> String {
    text.to_uppercase()
}

#[export]
pub fn output(size: f64) -> String {
    "x".repeat(size as usize)
}

// All receive an ordinary JS number[], not a TypedArray.
#[cfg(feature = "node")]
#[export]
pub fn sum(values: Vec<f64>) -> f64 {
    values.iter().sum()
}

#[cfg(feature = "neon")]
#[export]
pub fn sum(
    cx: &mut neon::context::FunctionContext,
    values: neon::handle::Handle<neon::types::JsArray>,
) -> neon::result::NeonResult<f64> {
    use neon::prelude::*;
    let mut total = 0.;
    for i in 0..values.len(cx) {
        total += values.get::<JsNumber, _, _>(cx, i)?.value(cx);
    }
    Ok(total)
}

#[cfg(target_arch = "wasm32")]
#[export]
pub fn sum(values: js_sys::Array) -> f64 {
    values.iter().map(|x| x.as_f64().unwrap()).sum()
}

#[cfg(feature = "node")]
#[export]
pub fn invoke(cb: napi::bindgen_prelude::Function<f64, f64>) -> napi::Result<f64> {
    cb.call(41.)
}

#[cfg(feature = "neon")]
#[export]
pub fn invoke(
    cx: &mut neon::context::FunctionContext,
    cb: neon::handle::Handle<neon::types::JsFunction>,
) -> neon::result::NeonResult<f64> {
    cb.bind(cx).arg(41.)?.call()
}

#[cfg(target_arch = "wasm32")]
#[export]
pub fn invoke(cb: js_sys::Function) -> f64 {
    cb.call1(&wasm_bindgen::JsValue::UNDEFINED, &41.into())
        .unwrap()
        .as_f64()
        .unwrap()
}

#[cfg(feature = "node")]
#[export]
pub fn read(obj: napi::bindgen_prelude::Object) -> napi::Result<f64> {
    Ok(obj.get::<f64>("x")?.unwrap())
}

#[cfg(feature = "neon")]
#[export]
pub fn read(
    cx: &mut neon::context::FunctionContext,
    obj: neon::handle::Handle<neon::types::JsObject>,
) -> neon::result::NeonResult<f64> {
    use neon::prelude::*;
    Ok(obj.get::<JsNumber, _, _>(cx, "x")?.value(cx))
}

#[cfg(target_arch = "wasm32")]
#[export]
pub fn read(obj: wasm_bindgen::JsValue) -> f64 {
    js_sys::Reflect::get(&obj, &"x".into())
        .unwrap()
        .as_f64()
        .unwrap()
}
