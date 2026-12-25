
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_9ed776edc4791e307cae7f1a7baf0bbae76b642a61527ab891e3ecec77224eb1(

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

let __rustier_output =(|| -> ::std::result::Result<::rustier::JsRef,_> {
let env: JsEnv = __rustier_env; JsRef::from(env, 42u32)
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
__rustier_bridge::SysValue::from(
	__rustier_output
).into_raw()
}
