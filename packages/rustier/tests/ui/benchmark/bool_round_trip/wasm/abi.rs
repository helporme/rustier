
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_553a20a5d6fdd46bc58d43dbb7e9a8c88d67b0811f02be5adc318568e0317bfb(
	__rustier_raw_0: bool
)->bool {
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
let __rustier_arg_0=__rustier_handle_0;

let __rustier_output =(|| -> bool {
let value: bool = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_output
}
