// Compare end-to-end calls with identical JS inputs and results. The binding
// libraries differ in how they expose ordinary arrays and object properties.
#[cfg(feature = "node")]
use napi_derive::napi as export;
#[cfg(feature = "neon")]
use neon::export;
#[cfg(target_os = "unknown")]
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
pub fn rotate(value: napi::bindgen_prelude::BigInt) -> napi::Result<u64> {
    let (_, bits, lossless) = value.get_u64();
    if !lossless {
        return Err(napi::Error::from_reason("expected a u64"));
    }
    Ok(bits.rotate_left(1))
}

#[cfg(feature = "neon")]
#[export]
pub fn rotate<'a>(
    cx: &mut neon::context::FunctionContext<'a>,
    value: neon::handle::Handle<'a, neon::types::JsBigInt>,
) -> neon::result::JsResult<'a, neon::types::JsBigInt> {
    use neon::result::ResultExt;
    let bits = value.to_u64(cx).or_throw(cx)?;
    Ok(neon::types::JsBigInt::from_u64(cx, bits.rotate_left(1)))
}

#[cfg(target_os = "unknown")]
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
        total += values.prop(cx, i).get::<f64>()?;
    }
    Ok(total)
}

#[cfg(target_os = "unknown")]
#[export]
pub fn sum(values: js_sys::Array) -> Result<f64, wasm_bindgen::JsValue> {
    values.iter().map(number).sum()
}

// Materialize owned Rust data, not a borrowed JS view. Consume both coordinates
// and the whole buffer so a binding cannot skip conversion of unused fields.
#[cfg_attr(feature = "node", napi_derive::napi(object))]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

fn checksum(points: Vec<Point>) -> f64 {
    std::hint::black_box(points)
        .iter()
        .map(|p| p.x + 2. * p.y)
        .sum()
}

#[cfg(feature = "node")]
#[export]
pub fn point(p: Point) -> f64 {
    p.x + 2. * p.y
}

#[cfg(feature = "node")]
#[export]
pub fn points(input: Vec<Point>) -> f64 {
    checksum(input)
}

#[cfg(feature = "neon")]
#[export]
pub fn point(
    cx: &mut neon::context::FunctionContext,
    input: neon::handle::Handle<neon::types::JsObject>,
) -> neon::result::NeonResult<f64> {
    let p = decode(cx, input)?;
    Ok(p.x + 2. * p.y)
}

#[cfg(feature = "neon")]
fn decode(
    cx: &mut neon::context::FunctionContext,
    obj: neon::handle::Handle<neon::types::JsObject>,
) -> neon::result::NeonResult<Point> {
    use neon::prelude::*;
    Ok(Point {
        x: obj.prop(cx, "x").get()?,
        y: obj.prop(cx, "y").get()?,
    })
}

#[cfg(feature = "neon")]
#[export]
pub fn points(
    cx: &mut neon::context::FunctionContext,
    input: neon::handle::Handle<neon::types::JsArray>,
) -> neon::result::NeonResult<f64> {
    use neon::prelude::*;
    let values = (0..input.len(cx))
        .map(|i| {
            let obj = input.prop(cx, i).get()?;
            decode(cx, obj)
        })
        .collect::<NeonResult<Vec<_>>>()?;
    Ok(checksum(values))
}

#[cfg(target_os = "unknown")]
fn number(value: wasm_bindgen::JsValue) -> Result<f64, wasm_bindgen::JsValue> {
    value.as_f64().ok_or_else(|| "expected a number".into())
}

#[cfg(target_os = "unknown")]
#[export]
extern "C" {
    pub type JsPoint;
    #[wasm_bindgen(method, getter, structural, catch)]
    fn x(this: &JsPoint) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
    #[wasm_bindgen(method, getter, structural, catch)]
    fn y(this: &JsPoint) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>;
}

#[cfg(target_os = "unknown")]
fn decode(obj: JsPoint) -> Result<Point, wasm_bindgen::JsValue> {
    Ok(Point {
        x: number(obj.x()?)?,
        y: number(obj.y()?)?,
    })
}

#[cfg(target_os = "unknown")]
#[export]
pub fn point(input: JsPoint) -> Result<f64, wasm_bindgen::JsValue> {
    let p = decode(input)?;
    Ok(p.x + 2. * p.y)
}

#[cfg(target_os = "unknown")]
#[export]
pub fn points(input: js_sys::Array<JsPoint>) -> Result<f64, wasm_bindgen::JsValue> {
    let points = input.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    Ok(checksum(points))
}

#[cfg(feature = "node")]
#[export]
pub fn typed(input: napi::bindgen_prelude::Float64Array) -> f64 {
    std::hint::black_box(input.to_vec()).iter().sum()
}

#[cfg(feature = "neon")]
#[export]
pub fn typed(
    cx: &mut neon::context::FunctionContext,
    input: neon::handle::Handle<neon::types::JsFloat64Array>,
) -> f64 {
    use neon::types::buffer::TypedArray;
    std::hint::black_box(input.as_slice(cx).to_vec())
        .iter()
        .sum()
}

#[cfg(target_os = "unknown")]
#[export]
pub fn typed(input: Vec<f64>) -> f64 {
    std::hint::black_box(input).iter().sum()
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

#[cfg(target_os = "unknown")]
#[export]
pub fn invoke(cb: js_sys::Function) -> Result<f64, wasm_bindgen::JsValue> {
    number(cb.call1(&wasm_bindgen::JsValue::UNDEFINED, &41.into())?)
}

#[cfg(feature = "node")]
#[export]
pub fn read(obj: napi::bindgen_prelude::Object) -> napi::Result<f64> {
    obj.get::<f64>("x")?
        .ok_or_else(|| napi::Error::from_reason("missing x"))
}

#[cfg(feature = "neon")]
#[export]
pub fn read(
    cx: &mut neon::context::FunctionContext,
    obj: neon::handle::Handle<neon::types::JsObject>,
) -> neon::result::NeonResult<f64> {
    use neon::prelude::*;
    obj.prop(cx, "x").get()
}

#[cfg(target_os = "unknown")]
#[export]
pub fn read(obj: &JsPoint) -> Result<f64, wasm_bindgen::JsValue> {
    number(obj.x()?)
}
