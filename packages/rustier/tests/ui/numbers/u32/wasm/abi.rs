
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8662bd3e89eeb1ea3f9ff7c6e7952b754249672b1d2a04374939eb2be514ac14(
	__rustier_raw_0: f64
)->f64 {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
#[allow(
	unused_imports
)]
use ::rustier::{
	FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs
};
#[allow(
	unused_imports
)]
use ::rustier_js_proc::__js_in_rs as js;
let __rustier_arg_0=(
	__rustier_handle_0
)as u32;

let __rustier_output =(|| -> u32 {
let value: u32 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
