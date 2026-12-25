
unsafe extern "C" fn __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0= __rustier_bridge::borrow(
			__rustier_args[0]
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

		let __rustier_output =(|| -> () {
let bytes: JsValue = __rustier_arg_0; drop(bytes);
		})();
		__rustier_output
		};
		__rustier_scope.undefined()
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
