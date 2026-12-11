
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_2208e20f2e14c100140ae8fe8a893d1424a4aa445fb00dd53ea64f4cd57d2a67(
	__rustier_raw_1: f64,
	__rustier_raw_2: u32
)->u32 {
let __rustier_handle_0=();
let __rustier_handle_1= __rustier_raw_1;
let __rustier_handle_2= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_2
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
let __rustier_arg_0=__rustier_handle_0;
let __rustier_arg_1=__rustier_handle_1;
let __rustier_arg_2=::rustier_runtime::JsValue::from(
	__rustier_handle_2
);

let __rustier_output =(|| -> ::rustier_runtime::JsValue {
let _: () = __rustier_arg_0; let _: f64 = __rustier_arg_1; __rustier_arg_2
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
