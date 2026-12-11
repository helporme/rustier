
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_cc5add69f97c80eb6e3f6b3648a99147fc8e744740680838447ef75ad8c6e5a8(
	__rustier_raw_0: u32
)->f64 {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
};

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
let __rustier_arg_0=::rustier_runtime::JsValue::from(
	__rustier_handle_0
);

let __rustier_output =(|| -> ::std::result::Result<u32,_> {

  let value: JsValue = __rustier_arg_0;
  Ok::<u32, JsCallError>(Vec::<u32>::from_js(value)?.len() as u32)

})();
__rustier_output.map(
	|__rustier_output|(
		__rustier_output
	)as f64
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
