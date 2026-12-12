
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_7f7732aed4c8ea02a056934132f7a107aac36e286b63850d8e97d7179e5a4b5b(

)->() {
let __rustier_output ={
#[allow(
	unused_imports
)]
use ::rustier::prelude::*;
#[allow(
	unused_imports
)]
use ::rustier::__private::__js_in_rs as js;

let __rustier_output =(|| -> ::std::result::Result<(),_> {
Err("example error".to_owned())
})();
__rustier_output.map(
	|__rustier_output|__rustier_output
).map_err(
	|error|{
		let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
		= error.into();
		__rustier_bridge::TransportError::Dynamic(
			error.to_string()
		)
	}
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
()
}
