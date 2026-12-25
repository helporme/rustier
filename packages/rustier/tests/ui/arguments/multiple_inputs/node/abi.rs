
unsafe extern "C" fn __rustier_7262fe9271267fd5312422569d50f08236ab31c7bdae24e125cf4fcfa45e17ed(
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
					__rustier_bridge::env_from_raw(
						env, data
					)
				};
				let __rustier_handle_0= ::rustier::JsValue::from_local(
					unsafe{
						__rustier_bridge::LocalValue::from_raw(
							&__rustier_env_handle, __rustier_args[0],
						)
					}
				);
				let __rustier_handle_1= ::rustier::JsValue::from_local(
					unsafe{
						__rustier_bridge::LocalValue::from_raw(
							&__rustier_env_handle, __rustier_args[1],
						)
					}
				);
				let __rustier_output ={
				#[allow(
					unused_imports
				)]
				use ::rustier::prelude::*;
				#[allow(
					unused_imports
				)]
				use ::rustier::__private::__js_in_rs as js;
				let __rustier_arg_0=__rustier_handle_0;
				let __rustier_arg_1=__rustier_handle_1;

				let __rustier_output =(|| -> ::rustier::JsValue {
let left = __rustier_arg_0; let right = __rustier_arg_1; let _ = left; right
				})();
				__rustier_output
				};
				__rustier_output.as_raw()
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
