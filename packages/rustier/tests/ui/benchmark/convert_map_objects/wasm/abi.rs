
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_09b2efe07fdb99aa280625c356a615bf720d2071444a762c5aa4dda6ffd8a971(
	__rustier_raw_0: u32
)->u32 {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
	)
};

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

let __rustier_output =(|| -> ::std::result::Result<::rustier_runtime::JsValue,_> {

  #[derive(rustier::FromJs, rustier::ToJs)]
  struct Item {
    id: u32,
    active: bool,
    label: String,
  }

  let value: JsValue = __rustier_arg_0;
  std::collections::HashMap::<u32, Item>::from_js(value)?.to_js(__rustier_env)

})();
__rustier_output.map(
	|__rustier_output|::rustier_runtime::transport::JsValueHandle::from(
		__rustier_output
	)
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
__rustier_output.into_raw()
}
