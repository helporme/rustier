
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_b37986d85421c4a48ce103eefa91049770b5eb191baab3c2c76fc650760f3256(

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
let env: JsEnv = __rustier_env; JsValue::number(env, 42)
})();
::rustier_runtime::transport::JsValueHandle::from(
	__rustier_output
)
};

__rustier_output.into_raw()
}
