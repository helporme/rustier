
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_545d91c00049c95082ab1cb1b6da5a6a73342dcf00480e0f529d6d7169033476(
	__rustier_raw_0: f64
)->u32 {
let __rustier_handle_0= __rustier_raw_0;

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
let __rustier_arg_0=(
	__rustier_handle_0
)as u32;

let __rustier_output =(|| -> ::rustier::JsRef {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    JsRef::from(__rustier_env, value).unwrap()

})();
__rustier_output
};

__rustier_bridge::SysValue::from(
	__rustier_output
).into_raw()
}
