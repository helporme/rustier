
unsafe extern "C" fn __rustier_d4fbc2852a382f8303dc46c1ad58a85416565d5f1d16bc8f660f37d27a1cca65(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;2]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0= __rustier_bridge::borrow(
			__rustier_args[0]
		);
		let __rustier_handle_1= __rustier_bridge::borrow(
			__rustier_args[1]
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
		let __rustier_arg_1=__rustier_handle_1;

		let __rustier_output =(|| -> ::rustier::JsValue {
let first = __rustier_arg_0; let second = __rustier_arg_1; second
		})();
		__rustier_output
		};
		__rustier_bridge::raw(
			__rustier_output
		)
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
