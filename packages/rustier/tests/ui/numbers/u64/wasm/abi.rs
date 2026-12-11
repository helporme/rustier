
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_84e6eb50ccee1370578d0238159b4a4e0d79d3394a07b7d32d5613a3f4606e90(
	__rustier_raw_0: u64
)->u64 {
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

let __rustier_output =(|| -> u64 {
let value: u64 = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_output
}
