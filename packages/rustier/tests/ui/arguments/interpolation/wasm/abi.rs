
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8edf2a92b93d1e58764933cd47b6f366f9c8466cccef8b18f299da6e6e9b544d(
	__rustier_raw_0: u32
)->u32 {
let __rustier_handle_0= ::rustier::JsValue::from(
	unsafe{
		__rustier_bridge::clone_from_raw(
			__rustier_raw_0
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

let __rustier_output =(|| -> ::rustier::JsValue {
__rustier_arg_0
})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_output.into()
)
}
