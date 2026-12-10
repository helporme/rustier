
unsafe extern "C" fn __rustier_2aeac8cef9b046465c4d8ca421c71ac1c85a0fdd0e413eb0bfdbef19657b6df5(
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
				let __rustier_handle_0= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[0]as usize, __rustier_env_handle
					)
				}.to_string().expect(
					"Expected a JavaScript string"
				);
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
				let __rustier_arg_0=__rustier_handle_0;

				let __rustier_output =(|| -> ::std::result::Result<u32,::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>> {

				    let text: String = __rustier_arg_0;
				    let value = text.parse::<u32>()?;
				    Ok(value)

				})();
				__rustier_output.map(
					|__rustier_output|(
						__rustier_output
					)as f64
				).map_err(
					|error|{
						let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
						= error.into();
						::rustier_runtime::transport::TransportError::Dynamic(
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
