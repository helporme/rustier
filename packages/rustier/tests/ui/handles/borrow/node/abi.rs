
unsafe extern "C" fn __rustier_1dcdfdde2172a3a93c4eee487f90913a1edaede44b7e27036ba2713a483f18ff(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();0];
				let mut argc =0;
				let mut data = ::std::ptr::null_mut();
				let status = unsafe{
					__rustier_napi::napi_get_cb_info(
						env, info, &mut argc, __rustier_args.as_mut_ptr(), ::std::ptr::null_mut(), &mut data
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					unsafe{
						__rustier_napi::napi_throw_error(
							env, ::std::ptr::null(), c"Could not read Rustier callback info".as_ptr()
						);
					}
					return ::std::ptr::null_mut();
				}
				let __rustier_env_handle = unsafe{
					__rustier_bridge::env_from_raw(
						env, data
					)
				};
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
				::rustier::JsValue::from(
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
						__rustier_bridge::throw_error(
							__rustier_env_handle, error
						);
						return ::std::ptr::null_mut();
					}
				};
				unsafe{
					__rustier_bridge::into_napi_value(
						__rustier_output.into()
					)
				}
			}
		)
	);
	match result{
		Ok(
			value
		)=> value, Err(
			_
		)=>{
			unsafe{
				__rustier_napi::napi_throw_error(
					env, ::std::ptr::null(), c"Rust macro panicked".as_ptr()
				);
			}
			::std::ptr::null_mut()
		}
	}
}

unsafe extern "C" fn __rustier_998165d5827fab4eb18b5ef07e0830b7e222f6e3ea6a1d57fef1b5f11fbc26ab(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();1];
				let mut argc =1;
				let mut data = ::std::ptr::null_mut();
				let status = unsafe{
					__rustier_napi::napi_get_cb_info(
						env, info, &mut argc, __rustier_args.as_mut_ptr(), ::std::ptr::null_mut(), &mut data
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					unsafe{
						__rustier_napi::napi_throw_error(
							env, ::std::ptr::null(), c"Could not read Rustier callback info".as_ptr()
						);
					}
					return ::std::ptr::null_mut();
				}
				let __rustier_env_handle = unsafe{
					__rustier_bridge::env_from_raw(
						env, data
					)
				};
				let mut raw = 0;
				let mut lossless = false;
				let status = unsafe{
					__rustier_napi::napi_get_value_bigint_uint64(
						env, __rustier_args[0], &mut raw, &mut lossless
					)
				};
				let(
					__rustier_napi::Status::napi_ok, true, Ok(
						__rustier_handle_0
					)
				)=(
					status, lossless,usize::try_from(
						raw
					)
				)else{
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
						__rustier_bridge::throw_error(
							__rustier_env_handle, error
						);
						return ::std::ptr::null_mut();
					}
				};
				{
					let mut value = ::std::ptr::null_mut();
					let status = unsafe{
						__rustier_napi::napi_create_double(
							env, __rustier_output, &mut value
						)
					};

					if status != __rustier_napi::Status::napi_ok{
						panic!(
							"Could not create a JavaScript number"
						);
					}
					value
				}
			}
		)
	);
	match result{
		Ok(
			value
		)=> value, Err(
			_
		)=>{
			unsafe{
				__rustier_napi::napi_throw_error(
					env, ::std::ptr::null(), c"Rust macro panicked".as_ptr()
				);
			}
			::std::ptr::null_mut()
		}
	}
}
