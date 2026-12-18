
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_7d2b3c48de83b71f4f7cf64f7f7373d468fb1573928325eff6ea80052c7f5b48(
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

let __rustier_output =(|| -> ::rustier::JsValue {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    JsValue::from(__rustier_env, value).unwrap()

})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_output.into()
)
}
