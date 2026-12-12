
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_b37986d85421c4a48ce103eefa91049770b5eb191baab3c2c76fc650760f3256(

)->u32 {
let __rustier_output ={
let __rustier_env = ::rustier::JsEnv::from(
	__rustier_bridge::env()
);
#[allow(
	unused_imports
)]
use ::rustier::prelude::*;
#[allow(
	unused_imports
)]
use ::rustier::__private::__js_in_rs as js;

let __rustier_output =(|| -> ::rustier::JsValue {
let env: JsEnv = __rustier_env; JsValue::number(env, 42)
})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_output.into()
)
}
