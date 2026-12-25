
unsafe extern "C" fn __rustier_70b85e25bc87997382be33e971c76a0fcab03cdbc7458c46654d3e10c5f52159(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let __rustier_handle_0=__rustier_args[0].as_f64().expect(
			"Expected a validated scalar"
		);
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
		let __rustier_arg_0=(
			__rustier_handle_0
		)as u32;

		let __rustier_output =(|| -> _ {

    let mut value = std::vec::Vec::<u32>::new();
    value.push(__rustier_arg_0);
    Rs::from(value)

		})();
		::rustier::JsRef::from(
			__rustier_env,__rustier_output
		).map_err(
			|error| __rustier_bridge::TransportError::Dynamic(
				error.to_string()
			)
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
