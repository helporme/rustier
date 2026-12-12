
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_5771e43e9b55509d65b25021e2b22fb54905c5472c48000616f99938d3d96be3(
	__rustier_raw_1: u32
)->u32 {
let __rustier_handle_0=();
let __rustier_handle_1= ::rustier::JsValue::from(
	unsafe{
		__rustier_bridge::clone_from_raw(
			__rustier_raw_1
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
let _: () = __rustier_arg_0; __rustier_arg_1
})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_output.into()
)
}
