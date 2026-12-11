
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_abbaad63da9b2e926beac363c356f8b70e0cdbb7e99636d683cce4f1976925de(
	__rustier_raw_0: f64,
	__rustier_raw_1: f64,
	__rustier_raw_2: f64,
	__rustier_raw_3: f64
)->() {
let __rustier_handle_0= __rustier_raw_0;
let __rustier_handle_1= __rustier_raw_1;
let __rustier_handle_2= __rustier_raw_2;
let __rustier_handle_3= __rustier_raw_3;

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
let __rustier_arg_1=__rustier_handle_1;
let __rustier_arg_2=__rustier_handle_2;
let __rustier_arg_3=__rustier_handle_3;

let __rustier_output =(|| -> () {

  let _: f64 = __rustier_arg_0;
  let _: f64 = __rustier_arg_1;
  let _: f64 = __rustier_arg_2;
  let _: f64 = __rustier_arg_3;

})();
__rustier_output
};

()
}
