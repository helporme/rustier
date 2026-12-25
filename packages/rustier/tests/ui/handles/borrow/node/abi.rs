
unsafe extern "C" fn __rustier_1dcdfdde2172a3a93c4eee487f90913a1edaede44b7e27036ba2713a483f18ff(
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

		let __rustier_output =(|| -> _ {
vec![1u32, 2, 3].into_handle()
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

unsafe extern "C" fn __rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;1]|{
		let __rustier_env_handle = __rustier_scope.env();
		let Some(
			__rustier_handle_0
		)= __rustier_bridge::borrow(
			__rustier_args[0]
		).as_usize()else{
			unsafe{
				__rustier_napi::napi_throw_type_error(
					env, ::std::ptr::null(),c"Rustier input 0: bigint outside usize range".as_ptr()
				);
			}
			return ::std::ptr::null_mut();
		};
		let __rustier_output ={
		(
			|| -> ::std::result::Result<_, __rustier_bridge::TransportError>{
				#[allow(
					unused_imports
				)]
				use ::rustier::prelude::*;
				#[allow(
					unused_imports
				)]
				use ::rustier::__private::__js_in_rs as js;
				let __rustier_owned_0= unsafe{
					__rustier_bridge::RustHandle::clone_from_raw(
						__rustier_handle_0
					)
				};
				let mut __rustier_guard_0= __rustier_owned_0.borrow::<_>().map_err(
					|error| __rustier_bridge::TransportError::Dynamic(
						error.to_string()
					)
				)?;
				let __rustier_arg_0=&*__rustier_guard_0;

				let __rustier_output =(|| -> u32 {

    let value: &std::vec::Vec<u32> = __rustier_arg_0;
    value.len() as u32

				})();
				Ok(
					(
						__rustier_output
					)as f64
				)
			}
		)()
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
