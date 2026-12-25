
unsafe extern "C" fn __rustier_395de53abf492fff7083cc90534229c1825096fca55564644a2953980309e38e(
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

		let __rustier_output =(|| -> ::std::result::Result<u32,::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>> {
Ok(20u32)
		})();
		__rustier_output.map(
			|__rustier_output|(
				__rustier_output
			)as f64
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
