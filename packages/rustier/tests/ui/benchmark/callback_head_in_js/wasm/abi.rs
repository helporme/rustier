
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_60307df6d7d18186838f6a54c0f4077b7daa6bfb0194939d9636f3c595a4adbf(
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
let value: u32 = __rustier_arg_0; value + 1
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
