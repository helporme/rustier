
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_0c207e5a7b70bfc303a604e766fa7e1ca24f4873eac88fad9b28dd3faf94ba5f(
	__rustier_raw_0: u32
)->f64 {
let __rustier_handle_0= __rustier_bridge::borrow(
	unsafe{
		__rustier_bridge::SysValue::borrow_raw(
			&__rustier_raw_0
		)
	}
);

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
		let __rustier_arg_0=__rustier_handle_0.to().map_err(
			|error| __rustier_bridge::TransportError::Dynamic(
				error.to_string()
			)
		)?;

		let __rustier_output =(|| -> ::std::result::Result<u32,::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>> {
		::std::result::Result::Ok(
			{

    let value: std::vec::Vec<u32> = take(__rustier_arg_0)?;
    value.len() as u32

			}
		)
		})();
		__rustier_output.map(
			|__rustier_output|(
				__rustier_output
			)as f64
		).map_err(
			|error|{
				let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
				= error.into();
				__rustier_bridge::TransportError::Dynamic(
					error.to_string()
				)
			}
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
