
unsafe extern "C" fn __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(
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
				let __rustier_arg_0=::rustier_runtime::JsValue::from(
					__rustier_handle_0
				);

				let __rustier_output =(|| -> () {
let bytes: JsValue = __rustier_arg_0; drop(bytes);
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
