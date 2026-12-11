
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_973d55c0b37dc3e01fa5ef7939408a46bd5ed0bc2121c43c39c809b6a57e8c8c(

)->u32 {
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

let __rustier_output =(|| -> ::rustier_runtime::JsValue {
let env: JsEnv = __rustier_env; env.new_number(42.0)
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
