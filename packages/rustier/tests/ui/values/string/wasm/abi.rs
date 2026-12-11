
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_3affb54f83521dda01e1b131f860e01d30ac0be2f52fc0fa46f24269622c3522(
	__rustier_raw_0: u32
)->u32 {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
}.to_string().expect(
	"Expected a JavaScript string"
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

let __rustier_output =(|| -> ::std::string::String {
let value: std::string::String = __rustier_arg_0; value
})();
__rustier_output
};

__RustierValueHandle::string(
	unsafe{
		__RustierEnvHandle::from_raw(
			0
		)
	}, &__rustier_output
).into_raw()
}
