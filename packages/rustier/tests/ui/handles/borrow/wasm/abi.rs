
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_1dcdfdde2172a3a93c4eee487f90913a1edaede44b7e27036ba2713a483f18ff(

)->u32 {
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

let __rustier_output =(|| -> _ {
vec![1u32, 2, 3].into_handle()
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

#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab(
	__rustier_raw_0: usize
)->f64 {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
(
	|| -> ::std::result::Result<_, __rustier_bridge::TransportError>{
		#[allow(
			unused_imports
		)]
		use ::rustier::prelude::*;
		#[allow(
			unused_imports
		)]
		use ::rustier::__private::__js_in_rs as js;
		let __rustier_owned_0= unsafe{
			__rustier_bridge::RustHandle::clone_from_raw(
				__rustier_handle_0
			)
		};
		let mut __rustier_guard_0= __rustier_owned_0.borrow::<_>().map_err(
			|error| __rustier_bridge::TransportError::Dynamic(
				error.to_string()
			)
		)?;
		let __rustier_arg_0=&*__rustier_guard_0;

		let __rustier_output =(|| -> u32 {

    let value: &std::vec::Vec<u32> = __rustier_arg_0;
    value.len() as u32

		})();
		Ok(
			(
				__rustier_output
			)as f64
		)
	}
)()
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
__rustier_output
}
