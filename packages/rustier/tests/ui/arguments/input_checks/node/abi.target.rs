
unsafe extern "C" fn __rustier_2208e20f2e14c100140ae8fe8a893d1424a4aa445fb00dd53ea64f4cd57d2a67(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();3];
				let mut argc =3;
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
				let __rustier_handle_0=();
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
				}let __rustier_handle_2= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[2]as usize, __rustier_env_handle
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
				let __rustier_arg_0=__rustier_handle_0;
				let __rustier_arg_1=__rustier_handle_1;
				let __rustier_arg_2=::rustier_runtime::JsValue::from(
					__rustier_handle_2
				);

				let __rustier_output =(|| -> ::rustier_runtime::JsValue {
				let _: () = __rustier_arg_0; let _: f64 = __rustier_arg_1; __rustier_arg_2
				})();
				::rustier_runtime::transport::JsValueHandle::from(
					__rustier_output
				)
				};
				unsafe{
					__rustier_output.into_napi_value()as __rustier_napi::napi_value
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
