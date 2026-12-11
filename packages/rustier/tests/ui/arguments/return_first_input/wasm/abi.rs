
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8a156f23017e77104f25b77d0c0a7683285bfb3b25d60cb2a00191f5f9930b94(
	__rustier_raw_0: u32,
	__rustier_raw_1: u32
)->u32 {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
};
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
let __rustier_arg_0=::rustier_runtime::JsValue::from(
	__rustier_handle_0
);
let __rustier_arg_1=::rustier_runtime::JsValue::from(
	__rustier_handle_1
);

let __rustier_output =(|| -> ::rustier_runtime::JsValue {
let first = __rustier_arg_0; let second = __rustier_arg_1; first
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
