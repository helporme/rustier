
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_c28f88f165ecd302b320140296a33884268ba2f760a1b06e6803d46c0362cfd6(
	__rustier_raw_0: u32
)->() {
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

let __rustier_output =(|| -> () {

  let value: JsValue = __rustier_arg_0;
  let mut array = value.as_typed_array().unwrap();
  let first = &mut unsafe { array.as_bytes_mut() }[0];
  *first = first.wrapping_add(1);

})();
__rustier_output
};

()
}
