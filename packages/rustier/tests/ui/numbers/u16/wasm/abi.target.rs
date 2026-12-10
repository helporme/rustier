
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_57f3858544e62c874e5682973ba129d13eaa973a44e77a17f1b8ca808bb8ffeb(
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
)as u16;

let __rustier_output =(|| -> u16 {
let value: u16 = __rustier_arg_0; value
})();
(
	__rustier_output
)as f64
};

__rustier_output
}
