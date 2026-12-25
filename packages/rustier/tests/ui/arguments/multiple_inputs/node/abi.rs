
unsafe extern "C" fn __rustier_7262fe9271267fd5312422569d50f08236ab31c7bdae24e125cf4fcfa45e17ed(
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
let left = __rustier_arg_0; let right = __rustier_arg_1; let _ = left; right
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
