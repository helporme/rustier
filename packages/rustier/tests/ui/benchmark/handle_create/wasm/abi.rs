
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_d28fd216fb5b53b0057b93adfe61d0066dba7c3448d85623991b864bc56c883c(

)->usize {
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

let __rustier_output =(|| -> _ {
[42u32; 1]
})();
::rustier_runtime::rust_handles::RustHandle::new(
	__rustier_output
).into_raw()
};

__rustier_output
}
