
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_b0bd5aa85fa4fb9a4339717951a0ceaac1fc904c601e74eb22e4cdf842850c91(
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
)as f32;

let __rustier_output =(|| -> f32 {
let value: f32 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
