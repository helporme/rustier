
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_67146494798fc4fcaa05f31a37f981aacfbbf93fe581ef99f82e549bbcefb62f(
	__rustier_raw_0: u32,
	__rustier_raw_1: f64
)->f64 {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
};
let __rustier_handle_1= __rustier_raw_1;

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
let __rustier_arg_0=::rustier_runtime::JsValue::from(
	__rustier_handle_0
);
let __rustier_arg_1=(
	__rustier_handle_1
)as u32;

let __rustier_output =(|| -> ::std::result::Result<u32,_> {

  let callback: JsValue = __rustier_arg_0;
  let input: u32 = __rustier_arg_1;
  let value = js!(return @{callback}(@{input}))?;
  Ok::<u32, JsCallError>(value.as_u32().unwrap() + 1)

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
