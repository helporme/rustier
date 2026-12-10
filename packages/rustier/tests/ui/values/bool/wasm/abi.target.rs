
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_ea3081819618f2e004e66e6a9ed9d078961f793fbeb89e979553b8463e9c0239(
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
let value: bool = __rustier_arg_0; !value
})();
__rustier_output
};

__rustier_output
}
