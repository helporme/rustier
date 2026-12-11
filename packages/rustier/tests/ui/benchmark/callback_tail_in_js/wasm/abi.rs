
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_63920203ada91e7c6e54cfd08b6576db387a11efb9090c45ee3a3969c53b4150(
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
let input: u32 = __rustier_arg_0; input
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
