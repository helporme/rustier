
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_c228d9da4f9f6ff003a7542ef97aa8e76ab5295a9615b2080e5add58a075936f(

)->f64 {
let __rustier_output ={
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

let __rustier_output =(|| -> ::std::result::Result<f64,_> {
Ok::<f64, JsCallError>(42.5)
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
__rustier_output
}
