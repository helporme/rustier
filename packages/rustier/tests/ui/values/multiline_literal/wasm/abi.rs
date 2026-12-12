
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_f33ed3994301417d69750ecfdd5e29292e14d12fe8d80a7d39a029c954c7f27a(

)->u32 {
let __rustier_output ={
#[allow(
	unused_imports
)]
use ::rustier::prelude::*;
#[allow(
	unused_imports
)]
use ::rustier::__private::__js_in_rs as js;

let __rustier_output =(|| -> ::std::string::String {
r#"first
  second

third"#.to_owned()
})();
__rustier_output
};

__rustier_bridge::into_raw(
	__rustier_bridge::SysValue::string(
		__rustier_bridge::env(), &__rustier_output
	)
)
}
