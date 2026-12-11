
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_65db7362223659b06067f9e4a5dfcb10c722b26a602aabdb1aa707c7fa714edf(
	__rustier_low_0: u64, __rustier_high_0: u64
)->u32 {
let __rustier_handle_0=(
	u128::from(
		__rustier_high_0
	)<< 64
)|u128::from(
	__rustier_low_0
);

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

let __rustier_output =(|| -> u128 {
let value: u128 = __rustier_arg_0; value
})();
__rustier_output
};

__RustierValueHandle::u128(
	unsafe{
		__RustierEnvHandle::from_raw(
			0
		)
	}, __rustier_output
).into_raw()
}
