
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_6b10b8d16ff65958eac3f78846d7cfadcebfd24401f3334d6d91204d0d74bd56(
	__rustier_raw_0: f64
)->usize {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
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

let __rustier_output =(|| -> _ {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    value

})();
__rustier_bridge::RustHandle::new(
	__rustier_output
).into_raw()
};

__rustier_output
}
