
unsafe extern "C" fn __rustier_f3d703e0c77b881696116c5d5f2594b67331d0d428b5297d078d09a52d1687c0(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let Some(
			__rustier_handle_0
		)= __rustier_bridge::borrow(
			__rustier_args[0]
		).as_i64()else{
			unsafe{
				__rustier_napi::napi_throw_type_error(
					env, ::std::ptr::null(),c"Rustier input 0: bigint outside i64 range".as_ptr()
				);
			}
			return ::std::ptr::null_mut();
		};
		let __rustier_output ={
		#[allow(
			unused_imports
		)]
		use ::rustier::prelude::*;
		#[allow(
			unused_imports
		)]
		use ::rustier::__private::__js_in_rs as js;
		let __rustier_arg_0=__rustier_handle_0;

		let __rustier_output =(|| -> i64 {
let value: i64 = __rustier_arg_0; value
		})();
		__rustier_output
		};
		__rustier_scope.i64(
			__rustier_output
		)
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
