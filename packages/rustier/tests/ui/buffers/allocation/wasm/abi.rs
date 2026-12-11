
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(
	__rustier_raw_0: u32
)->() {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
};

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
let __rustier_arg_0=::rustier_runtime::JsValue::from(
	__rustier_handle_0
);

let __rustier_output =(|| -> () {
let bytes: JsValue = __rustier_arg_0; drop(bytes);
})();
__rustier_output
};

()
}
