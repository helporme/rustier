
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_f33ed3994301417d69750ecfdd5e29292e14d12fe8d80a7d39a029c954c7f27a(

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
r#"first
  second

third"#.to_owned()
})();
__rustier_output
};

__RustierValueHandle::string(
	unsafe{
		__RustierEnvHandle::from_raw(
			0
		)
	}, &__rustier_output
).into_raw()
}
