
unsafe extern "C" fn __rustier_0df90214cdcbc25ec0bc035340abea8e2811bfbba941f4ba9af03b945fe61ab5(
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
						let mut __rustier_guard_0= __rustier_owned_0.borrow_mut::<_>().map_err(
							|error| ::rustier_runtime::transport::TransportError::Dynamic(
								error.to_string()
							)
						)?;
						let __rustier_arg_0=&mut *__rustier_guard_0;

						let __rustier_output =(|| -> () {

  let value: &mut [u32; 1] = __rustier_arg_0;
  value[0] = value[0].wrapping_add(1);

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
