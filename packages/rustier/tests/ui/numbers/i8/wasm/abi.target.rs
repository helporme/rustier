
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_2f6349ad419e7a02ac7992dcadba7b82c716454108e6607a36cf62af2e5bae39(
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
)as i8;

let __rustier_output =(|| -> i8 {
let value: i8 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
