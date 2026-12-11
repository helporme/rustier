
unsafe extern "C" fn __rustier_d28fd216fb5b53b0057b93adfe61d0066dba7c3448d85623991b864bc56c883c(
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
[42u32; 1]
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
