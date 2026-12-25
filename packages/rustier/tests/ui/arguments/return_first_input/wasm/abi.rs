
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8a156f23017e77104f25b77d0c0a7683285bfb3b25d60cb2a00191f5f9930b94(
	__rustier_raw_0: u32,
	__rustier_raw_1: u32
)->u32 {
let __rustier_handle_0= __rustier_bridge::borrow(
	unsafe{
		__rustier_bridge::SysValue::borrow_raw(
			&__rustier_raw_0
		)
	}
);
let __rustier_handle_1= __rustier_bridge::borrow(
	unsafe{
		__rustier_bridge::SysValue::borrow_raw(
			&__rustier_raw_1
		)
	}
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
let __rustier_arg_1=__rustier_handle_1;

let __rustier_output =(|| -> ::rustier::JsValue {
let first = __rustier_arg_0; let second = __rustier_arg_1; first
})();
__rustier_output
};

__rustier_bridge::raw(
	__rustier_output
)
}
