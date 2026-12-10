
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_b461c4a78b7e20c9f170169884d626a71cc3316b7cd813fd51f83d8432d9eab0(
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
let __rustier_arg_0=__rustier_handle_0;

let __rustier_output =(|| -> f64 {
let value: f64 = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_output
}
