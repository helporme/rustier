
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_fcb2e38afeb8ae8090edede5f4dddadbe5a0da30a95cd398d8bb12957e724cd6(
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
  let mut array = rustier::JsTypedArray::<u8>::from_js(value).unwrap();
  let first = &mut unsafe { array.as_mut_slice() }[0];
  *first = first.wrapping_add(1);

})();
__rustier_output
};

()
}
