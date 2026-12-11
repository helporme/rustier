
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_eb64009830870c1d2162de0768af9378e995735745f62ecca5cb19c4f495fec5(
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
)as i16;

let __rustier_output =(|| -> i16 {
let value: i16 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
