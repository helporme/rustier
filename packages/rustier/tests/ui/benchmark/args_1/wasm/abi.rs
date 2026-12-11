
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_e840b8ec7f5dcaeb2da4ae494c33760a1ca1b4351ca192b386aae3b7d8c6ff72(
	__rustier_raw_0: f64
)->() {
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

let __rustier_output =(|| -> () {
let _: f64 = __rustier_arg_0;
})();
__rustier_output
};

()
}
