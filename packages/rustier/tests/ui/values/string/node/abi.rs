
unsafe extern "C" fn __rustier_3affb54f83521dda01e1b131f860e01d30ac0be2f52fc0fa46f24269622c3522(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0= __rustier_args[0].to_string().expect(
			"Expected a JavaScript string"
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

		let __rustier_output =(|| -> ::std::string::String {
let value: std::string::String = __rustier_arg_0; value
		})();
		__rustier_output
		};
		__rustier_scope.string(
			&__rustier_output
		)
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
