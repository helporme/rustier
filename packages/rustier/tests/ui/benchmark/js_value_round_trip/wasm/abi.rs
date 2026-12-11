
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_033c671ee988aca67f75fc8e1b04c4d18c0846689400d7c4b7a0b6d69804404b(
	__rustier_raw_0: u32
)->u32 {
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

let __rustier_output =(|| -> ::rustier_runtime::JsValue {
let value: JsValue = __rustier_arg_0; value
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
