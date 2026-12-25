
unsafe extern "C" fn __rustier_6b99cf2039d06fdb4d0865037bb8095f444b44b0eb373bf85b256205c1e9c718(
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
let value: &Vec<u32> = __rustier_arg_0; value[1]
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

unsafe extern "C" fn __rustier_722125c337a8e89bc6ba6a7bc3577b1f8fa7453a9cb5b28a934e188a36895510(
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
vec![1u32].into_handle()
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

unsafe extern "C" fn __rustier_89f68995cb7d68a3e203f0d8a8fc16fe90d7a3e32c19cd74ffaf9f97b3460a1f(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args:[__rustier_bridge::LocalValue;2]|{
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
		let __rustier_handle_1=__rustier_args[1].as_f64().expect(
			"Expected a validated scalar"
		);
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
				let mut __rustier_guard_0= __rustier_owned_0.borrow_mut::<_>().map_err(
					|error| __rustier_bridge::TransportError::Dynamic(
						error.to_string()
					)
				)?;
				let __rustier_arg_0=&mut *__rustier_guard_0;
				let __rustier_arg_1=(
					__rustier_handle_1
				)as u32;

				let __rustier_output =(|| -> () {

    let value: &mut std::vec::Vec<u32> = __rustier_arg_0;
    value.push(__rustier_arg_1);

				})();
				Ok(
					__rustier_output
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
		__rustier_scope.undefined()
	};
	unsafe{
		__rustier_bridge::HandleScope::callback(
			env, info, run
		)
	}
}
