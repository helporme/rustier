
unsafe extern "C" fn __rustier_6b99cf2039d06fdb4d0865037bb8095f444b44b0eb373bf85b256205c1e9c718(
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
					__RustierEnvHandle::from_raw(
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
					|| -> ::std::result::Result<_, ::rustier_runtime::transport::TransportError>{
						#[allow(
							unused_imports
						)]
						use ::rustier::{
							FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs
						};
						#[allow(
							unused_imports
						)]
						use ::rustier_js_proc::__js_in_rs as js;
						let __rustier_owned_0= unsafe{
							::rustier_runtime::rust_handles::RustHandle::clone_from_raw(
								__rustier_handle_0
							)
						};
						let mut __rustier_guard_0= __rustier_owned_0.borrow::<_>().map_err(
							|error| ::rustier_runtime::transport::TransportError::Dynamic(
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

unsafe extern "C" fn __rustier_89f68995cb7d68a3e203f0d8a8fc16fe90d7a3e32c19cd74ffaf9f97b3460a1f(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();2];
				let mut argc =2;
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
					__RustierEnvHandle::from_raw(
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
				let mut __rustier_handle_1: f64 = 0.0;
				let status = unsafe{
					__rustier_napi::napi_get_value_double(
						env, __rustier_args[1], &mut __rustier_handle_1
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					panic!(
						"Expected a JavaScript number"
					);
				}let __rustier_output ={
				(
					|| -> ::std::result::Result<_, ::rustier_runtime::transport::TransportError>{
						#[allow(
							unused_imports
						)]
						use ::rustier::{
							FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs
						};
						#[allow(
							unused_imports
						)]
						use ::rustier_js_proc::__js_in_rs as js;
						let __rustier_owned_0= unsafe{
							::rustier_runtime::rust_handles::RustHandle::clone_from_raw(
								__rustier_handle_0
							)
						};
						let mut __rustier_guard_0= __rustier_owned_0.borrow_mut::<_>().map_err(
							|error| ::rustier_runtime::transport::TransportError::Dynamic(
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
				{
					let mut undefined = ::std::ptr::null_mut();
					let status = unsafe{
						__rustier_napi::napi_get_undefined(
							env, &mut undefined
						)
					};
					if status != __rustier_napi::Status::napi_ok{
						unsafe{
							__rustier_napi::napi_throw_error(
								env, ::std::ptr::null(), c"Could not obtain undefined".as_ptr()
							);
						}
						return ::std::ptr::null_mut();
					}
					undefined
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

unsafe extern "C" fn __rustier_c9f8574ec6d3dbb2dcfc400d616a8e6de48da40f25074940e404df8ae915a4a9(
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
					__RustierEnvHandle::from_raw(
						env, data
					)
				};
				let __rustier_output ={
				#[allow(
					unused_imports
				)]
				use ::rustier::{
					FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs
				};
				#[allow(
					unused_imports
				)]
				use ::rustier_js_proc::__js_in_rs as js;

				let __rustier_output =(|| -> _ {
vec![1u32]
				})();
				::rustier_runtime::rust_handles::RustHandle::new(
					__rustier_output
				).into_raw()
				};
				{
					let mut value = ::std::ptr::null_mut();
					let status = unsafe{
						__rustier_napi::napi_create_bigint_uint64(
							env, __rustier_output as u64, &mut value
						)
					};
					if status != __rustier_napi::Status::napi_ok{
						panic!(
							"Could not create a JavaScript bigint"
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
