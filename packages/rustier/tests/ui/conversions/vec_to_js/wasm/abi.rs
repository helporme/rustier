
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_030003ff12318a317ca57323256a351bef68b13746a54e1110f8602a5133c68a(
	__rustier_raw_0: f64
)->u32 {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
let __rustier_env = ::rustier_runtime::JsEnv::from(
	unsafe{
		__RustierEnvHandle::from_raw(
			0
		)
	}
);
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
let __rustier_arg_0=(
	__rustier_handle_0
)as u32;

let __rustier_output =(|| -> ::rustier_runtime::JsValue {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    value.to_js(__rustier_env).unwrap()

})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
