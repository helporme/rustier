
unsafe extern "C" fn __rustier_f33ed3994301417d69750ecfdd5e29292e14d12fe8d80a7d39a029c954c7f27a(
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

		let __rustier_output =(|| -> ::std::string::String {
r#"first
  second

third"#.to_owned()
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
