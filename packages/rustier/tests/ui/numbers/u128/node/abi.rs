
unsafe extern "C" fn __rustier_65db7362223659b06067f9e4a5dfcb10c722b26a602aabdb1aa707c7fa714edf(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0=__rustier_args[0].as_u128().expect(
			"Expected a validated scalar"
		);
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

		let __rustier_output =(|| -> u128 {
let value: u128 = __rustier_arg_0; value
		})();
		__rustier_output
		};
		__rustier_scope.u128(
			__rustier_output
		)
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
