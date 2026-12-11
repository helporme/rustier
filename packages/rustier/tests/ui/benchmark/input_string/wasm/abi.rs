
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_ebede6271eccf4485671a8f28cf87160ecfc9e3e070d48377dcdbc5daf5a3a74(
	__rustier_raw_0: u32
)->() {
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

let __rustier_output =(|| -> () {
let _: String = __rustier_arg_0;
})();
__rustier_output
};

()
}
