
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_70340068d6ab466785cfa7bee8e697cc9efdcdf3cdd3b4fd3c9d476246aa7778(
	__rustier_raw_0: usize
)->usize {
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

let __rustier_output =(|| -> usize {
let value: usize = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_output
}
