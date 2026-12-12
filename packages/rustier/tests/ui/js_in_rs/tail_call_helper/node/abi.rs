
unsafe extern "C" fn __rustier_819352a3f6c70257b733931acec8b7af56439652985d88079747152a49c84ec8(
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
				}let __rustier_output ={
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
				let __rustier_arg_0=(
					__rustier_handle_0
				)as u32;

				let __rustier_output =(|| -> ::std::result::Result<::rustier::JsValue,_> {

  fn make_object(env: JsEnv, input: u32) -> Result<JsValue, JsCallError> {
    rustier::js!(return { value: @{input} }).at(env)
  }

  let input: u32 = __rustier_arg_0;
  make_object(__rustier_env, input + 1)

				})();
				__rustier_output.map(
					|__rustier_output|__rustier_output
				).map_err(
					|error|{
						let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>
						= error.into();
						__rustier_bridge::TransportError::Dynamic(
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
