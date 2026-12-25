
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_70b85e25bc87997382be33e971c76a0fcab03cdbc7458c46654d3e10c5f52159(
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

let __rustier_output =(|| -> _ {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    Rs::from(value)

})();
::rustier::JsRef::from(
	__rustier_env,__rustier_output
).map_err(
	|error| __rustier_bridge::TransportError::Dynamic(
		error.to_string()
	)
)
};

let __rustier_output = match __rustier_output{
	Ok(
		value
	)=> value, Err(
		error
	)=>{
		__rustier_bridge::set_error(
			error
		);
		return ::std::default::Default::default();
	}
};
__rustier_bridge::SysValue::from(
	__rustier_output
).into_raw()
}
