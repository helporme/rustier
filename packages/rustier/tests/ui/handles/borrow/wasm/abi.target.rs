
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_5f05daa3cd50ec47bb6f8a4d88560d25a1ec6a0106952bffc105046024a6a51e(

)->usize {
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

let __rustier_output =(|| -> _ {
vec![1u32, 2, 3]
})();
::rustier_runtime::rust_handles::RustHandle::new(
	__rustier_output
).into_raw()
};

__rustier_output
}

#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab(
	__rustier_raw_0: usize
)->f64 {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
(
	|| -> ::std::result::Result<_, ::rustier_runtime::transport::TransportError>{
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
		let __rustier_owned_0= unsafe{
			::rustier_runtime::rust_handles::RustHandle::clone_from_raw(
				__rustier_handle_0
			)
		};
		let mut __rustier_guard_0= __rustier_owned_0.borrow::<_>().map_err(
			|error| ::rustier_runtime::transport::TransportError::Dynamic(
				error.to_string()
			)
		)?;
		let __rustier_arg_0=&*__rustier_guard_0;

		let __rustier_output =(|| -> u32 {

    let value: &std::vec::Vec<u32> = __rustier_arg_0;
    value.len() as u32

		})();
		Ok(
			(
				__rustier_output
			)as f64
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
