
unsafe extern "C" fn __rustier_abbaad63da9b2e926beac363c356f8b70e0cdbb7e99636d683cce4f1976925de(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();4];
				let mut argc =4;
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
				let mut __rustier_handle_0: f64 = 0.0;
				let status = unsafe{
					__rustier_napi::napi_get_value_double(
						env, __rustier_args[0], &mut __rustier_handle_0
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					panic!(
						"Expected a JavaScript number"
					);
				}let mut __rustier_handle_1: f64 = 0.0;
				let status = unsafe{
					__rustier_napi::napi_get_value_double(
						env, __rustier_args[1], &mut __rustier_handle_1
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					panic!(
						"Expected a JavaScript number"
					);
				}let mut __rustier_handle_2: f64 = 0.0;
				let status = unsafe{
					__rustier_napi::napi_get_value_double(
						env, __rustier_args[2], &mut __rustier_handle_2
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					panic!(
						"Expected a JavaScript number"
					);
				}let mut __rustier_handle_3: f64 = 0.0;
				let status = unsafe{
					__rustier_napi::napi_get_value_double(
						env, __rustier_args[3], &mut __rustier_handle_3
					)
				};
				if status != __rustier_napi::Status::napi_ok{
					panic!(
						"Expected a JavaScript number"
					);
				}let __rustier_output ={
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
				let __rustier_arg_1=__rustier_handle_1;
				let __rustier_arg_2=__rustier_handle_2;
				let __rustier_arg_3=__rustier_handle_3;

				let __rustier_output =(|| -> () {

  let _: f64 = __rustier_arg_0;
  let _: f64 = __rustier_arg_1;
  let _: f64 = __rustier_arg_2;
  let _: f64 = __rustier_arg_3;

				})();
				__rustier_output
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
