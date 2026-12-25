
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_41d78739d8d21c0d0abf40630bdfa0ba8a8f4854192c3f54d53b544c017f4a8f(
	__rustier_raw_0: f64,
	__rustier_raw_1: u32
)->u32 {
let __rustier_handle_0= __rustier_raw_0;
let __rustier_handle_1= __rustier_bridge::borrow(
	unsafe{
		__rustier_bridge::SysValue::borrow_raw(
			&__rustier_raw_1
		)
	}
);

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
let __rustier_arg_0=(
	__rustier_handle_0
)as i32;
let __rustier_arg_1=__rustier_handle_1;

let __rustier_output =(|| -> ::std::result::Result<::rustier::JsRef,_> {

  let input: i32 = __rustier_arg_0;
  let callback: JsValue = __rustier_arg_1;

  if input < 0 {
    return Err(JsError::new("negative input"));
  }
  if input == 0 {
    js!(return @{callback}("zero"))
  } else {
    js!(return @{callback}("positive", @{input + 1}))
  }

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
