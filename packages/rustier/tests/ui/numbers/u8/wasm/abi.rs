
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa(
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
)as u8;

let __rustier_output =(|| -> u8 {
let x: u8 = __rustier_arg_0; x
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
