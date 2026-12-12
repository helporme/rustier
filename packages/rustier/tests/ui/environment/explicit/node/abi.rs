
unsafe extern "C" fn __rustier_b37986d85421c4a48ce103eefa91049770b5eb191baab3c2c76fc650760f3256(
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

				let __rustier_output =(|| -> ::rustier::JsValue {
let env: JsEnv = __rustier_env; JsValue::number(env, 42)
				})();
				__rustier_output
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
