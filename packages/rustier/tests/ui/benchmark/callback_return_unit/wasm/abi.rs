
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_df00985d0ba4cb8395ab6e04cd9f60ef49b279c6d6056a9599bbc0491e0d9bd0(

)->() {
let __rustier_output ={
let __rustier_env = ::rustier_runtime::JsEnv::from(
	unsafe{
		__RustierEnvHandle::from_raw(
			0
		)
	}
);
#[allow(
	unused_imports
)]
use ::rustier::{
	FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs
};
#[allow(
	unused_imports
)]
use ::rustier_js_proc::__js_in_rs as js;

let __rustier_output =(|| -> ::std::result::Result<(),_> {
js!(void 0)
})();
__rustier_output.map(
	|__rustier_output|__rustier_output
).map_err(
	|error|{
		let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
		= error.into();
		::rustier_runtime::transport::TransportError::Dynamic(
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
		unsafe{
			__RustierEnvHandle::from_raw(
				0
			)
		}.set_error(
			error
		);
		return ::std::default::Default::default();
	}
};
()
}
