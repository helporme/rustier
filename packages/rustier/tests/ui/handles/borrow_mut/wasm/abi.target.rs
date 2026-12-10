
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_89f68995cb7d68a3e203f0d8a8fc16fe90d7a3e32c19cd74ffaf9f97b3460a1f(
	__rustier_raw_0: usize,
	__rustier_raw_1: f64
)->() {
let __rustier_handle_0= __rustier_raw_0;
let __rustier_handle_1= __rustier_raw_1;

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
		let mut __rustier_guard_0= __rustier_owned_0.borrow_mut::<_>().map_err(
			|error| ::rustier_runtime::transport::TransportError::Dynamic(
				error.to_string()
			)
		)?;
		let __rustier_arg_0=&mut *__rustier_guard_0;
		let __rustier_arg_1=(
			__rustier_handle_1
		)as u32;

		let __rustier_output =(|| -> () {

		    let value: &mut std::vec::Vec<u32> = __rustier_arg_0;
		    value.push(__rustier_arg_1);

		})();
		Ok(
			__rustier_output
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
()
}
