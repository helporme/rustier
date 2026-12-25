
unsafe extern "C" fn __rustier_92804905529174fcd5ef87ba5a097930f57f7bd1bfa093e16f11317ba5caab90(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;0]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_output ={
		#[allow(
			unused_imports
		)]
		use ::rustier::prelude::*;
		#[allow(
			unused_imports
		)]
		use ::rustier::__private::__js_in_rs as js;

		let __rustier_output =(|| -> () {
()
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
