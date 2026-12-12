
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_a8a0db77f7bd009567fd70e7fbbb3ee1bdbedb162dd85c77069d36af38039002(
	__rustier_low_0: u64, __rustier_high_0: u64
)->u32 {
let __rustier_handle_0=(
	i128::from(
		__rustier_high_0
	)<< 64
)|i128::from(
	__rustier_low_0
);

let __rustier_output ={
#[allow(
	unused_imports
)]
use ::rustier::prelude::*;
#[allow(
	unused_imports
)]
use ::rustier::__private::__js_in_rs as js;
let __rustier_arg_0=__rustier_handle_0;

let __rustier_output =(|| -> i128 {
let value: i128 = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_bridge::into_raw(
	::rustier::JsValue::bigint(
		__rustier_bridge::env().into(), __rustier_output
	).into()
)
}
