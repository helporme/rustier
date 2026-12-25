
unsafe extern "C" fn __rustier_2208e20f2e14c100140ae8fe8a893d1424a4aa445fb00dd53ea64f4cd57d2a67(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;3]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0=();
		let __rustier_handle_1=__rustier_args[1].as_f64().expect(
			"Expected a validated scalar"
		);
		let __rustier_handle_2= __rustier_bridge::borrow(
			__rustier_args[2]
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
		let __rustier_arg_2=__rustier_handle_2;

		let __rustier_output =(|| -> ::rustier::JsValue {
let _: () = __rustier_arg_0; let _: f64 = __rustier_arg_1; __rustier_arg_2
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
