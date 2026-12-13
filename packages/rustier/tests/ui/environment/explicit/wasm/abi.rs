
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8914aad32888b4031abfa3ee7e7e7b6f44feca0ed2bb34f4881268a1e26988b5(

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

let __rustier_output =(|| -> ::std::result::Result<::rustier::JsValue,_> {
let env: JsEnv = __rustier_env; 42u32.to_js(env)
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
__rustier_bridge::into_raw(
	__rustier_output.into()
)
}
