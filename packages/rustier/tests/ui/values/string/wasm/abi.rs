
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_3affb54f83521dda01e1b131f860e01d30ac0be2f52fc0fa46f24269622c3522(
	__rustier_raw_0: u32
)->u32 {
let __rustier_handle_0= unsafe{
	__rustier_bridge::SysValue::borrow_raw(
		&__rustier_raw_0
	)
}.to_string().expect(
	"Expected a JavaScript string"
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

let __rustier_output =(|| -> ::std::string::String {
let value: std::string::String = __rustier_arg_0; value
})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_bridge::SysValue::string(
		__rustier_bridge::env(), &__rustier_output
	)
)
}
