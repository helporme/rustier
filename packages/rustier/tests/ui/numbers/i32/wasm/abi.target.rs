
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_cc08eb161d6c24a9d1b99e24d0543b404a5b6611ef75012e6204202068c32ef5(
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
)as i32;

let __rustier_output =(|| -> i32 {
let value: i32 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
