
unsafe extern "C" fn __rustier_9ed776edc4791e307cae7f1a7baf0bbae76b642a61527ab891e3ecec77224eb1(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;0]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_output ={
		let __rustier_env = ::rustier::JsEnv::from(
			__rustier_env_handle
		);
		#[allow(
			unused_imports
		)]
		use ::rustier::prelude::*;
		#[allow(
			unused_imports
		)]
		use ::rustier::__private::__js_in_rs as js;

		let __rustier_output =(|| -> ::std::result::Result<::rustier::JsRef,_> {
let env: JsEnv = __rustier_env; JsRef::from(env, 42u32)
		})();
		__rustier_output.map(
			|__rustier_output|__rustier_output
		).map_err(
			|error|{
				let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
				= error.into();
				__rustier_bridge::TransportError::Dynamic(
					error.to_string()
				)
			}
		)
		};
		let __rustier_output = match __rustier_output{
			Ok(
				value
			)=> value, Err(
				error
			)=>{
				__rustier_env_handle.throw_error(
					error
				);
				return ::std::ptr::null_mut();
			}
		};
		unsafe{
			__rustier_bridge::SysValue::from(
				__rustier_output
			).into_napi_value()
		}
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
