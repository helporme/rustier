
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_f3d703e0c77b881696116c5d5f2594b67331d0d428b5297d078d09a52d1687c0(
	__rustier_raw_0: i64
)->i64 {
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

let __rustier_output =(|| -> i64 {
let value: i64 = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_output
}
