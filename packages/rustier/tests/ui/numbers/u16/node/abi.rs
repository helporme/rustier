
unsafe extern "C" fn __rustier_57f3858544e62c874e5682973ba129d13eaa973a44e77a17f1b8ca808bb8ffeb(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0=__rustier_args[0].as_f64().expect(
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
		let __rustier_arg_0=(
			__rustier_handle_0
		)as u16;

		let __rustier_output =(|| -> u16 {
let value: u16 = __rustier_arg_0; value
		})();
		(
			__rustier_output
		)as f64
		};
		__rustier_scope.number(
			__rustier_output
		)
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
