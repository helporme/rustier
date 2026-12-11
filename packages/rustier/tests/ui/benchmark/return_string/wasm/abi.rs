
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_f4e5c65c864b51b04f206007d04e6ea7334492d4b509498311fea28dca0ab8ab(

)->u32 {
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

let __rustier_output =(|| -> ::std::string::String {
"Rustier: café 🌿".to_owned()
})();
__rustier_output
};

unsafe{
	__RustierEnvHandle::from_raw(
		0
	)
}.new_string(
	&__rustier_output
).into_raw()
}
