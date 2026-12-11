
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_5771e43e9b55509d65b25021e2b22fb54905c5472c48000616f99938d3d96be3(
	__rustier_raw_1: u32
)->u32 {
let __rustier_handle_0=();
let __rustier_handle_1= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_1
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
let __rustier_arg_1=::rustier_runtime::JsValue::from(
	__rustier_handle_1
);

let __rustier_output =(|| -> ::rustier_runtime::JsValue {
let _: () = __rustier_arg_0; __rustier_arg_1
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
