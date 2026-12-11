#[allow(
	unused_imports
)]
use ::rustier_runtime::transport::{
	JsEnvHandle as __RustierEnvHandle, JsValueHandle as __RustierValueHandle,
	napi_sys as __rustier_napi
};
unsafe extern "C" fn __rustier_drop_handle(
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
				unsafe{
					::rustier_runtime::rust_handles::RustHandle::drop_raw(
						__rustier_handle_0
					);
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
}fn import___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
fn import___rustier_new_handle<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let handle = __RustierEnvHandle::from(
		_env
	);
	let imports = unsafe{
		handle.static_data::<__RustierBridgeState>()
	}.and_then(
		|state| state.get()
	).ok_or_else(
		::rustier_runtime::JsCallError::unbound
	)?;
	let value = imports.__rustier_new_handle.call(
		args.map(
			__RustierValueHandle::from
		)
	).map_err(
		::rustier_runtime::JsValue::from
	)?;
	Ok(
		value.into()
	)
}
struct __RustierImports{
	__rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd: ::rustier_runtime::transport::NodeFunction,
	__rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c: ::rustier_runtime::transport::NodeFunction,
	__rustier_new_handle: ::rustier_runtime::transport::NodeFunction
}
type __RustierBridgeState = ::std::cell::OnceCell<__RustierImports>;
unsafe extern "C" fn __rustier_bind(
	env: __rustier_napi::napi_env, info: __rustier_napi::napi_callback_info
)-> __rustier_napi::napi_value{
	let result = ::std::panic::catch_unwind(
		::std::panic::AssertUnwindSafe(
			||{
				let mut __rustier_args =[::std::ptr::null_mut();14];
				let mut argc =14;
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
				let __rustier_handle_1= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[1]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_2= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[2]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_3= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[3]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_4= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[4]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_5= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[5]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_6= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[6]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_7= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[7]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_8= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[8]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_9= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[9]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_10= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[10]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_11= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[11]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_12= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[12]as usize, __rustier_env_handle
					)
				};
				let __rustier_handle_13= unsafe{
					__RustierValueHandle::from_napi_value(
						__rustier_args[13]as usize, __rustier_env_handle
					)
				};
				let __rustier_output ={
				(
					|| -> Result<(), ::rustier_runtime::transport::TransportError>{
						let state = unsafe{
							__rustier_env_handle.static_data::<__RustierBridgeState>()
						}.ok_or(
							::rustier_runtime::transport::TransportError::Static(
								"Missing Rustier static data"
							)
						)?;
						if state.get().is_none(){
							let imports = __RustierImports{
								__rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_0
								)?,
								__rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_1
								)?,
								__rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_2
								)?,
								__rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_3
								)?,
								__rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_4
								)?,
								__rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_5
								)?,
								__rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_6
								)?,
								__rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_7
								)?,
								__rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_8
								)?,
								__rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_9
								)?,
								__rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_10
								)?,
								__rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_11
								)?,
								__rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_12
								)?,
								__rustier_new_handle: ::rustier_runtime::transport::NodeFunction::bind(
									__rustier_handle_13
								)?
							};
							let _ = state.set(
								imports
							);
						}
						Ok(
							()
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
}fn __rustier_input(
	env: ::rustier_runtime::JsEnv, input: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	let env_handle = __RustierEnvHandle::from(
		env
	);
	match input.into_value(
		env_handle
	){
		Ok(
			value
		)=> Ok(
			value
		),
		Err(
			handle
		)=>{
			let pointer = env_handle.new_string(
				&handle.as_raw().to_string()
			);
			let value = import___rustier_new_handle(
				env,[pointer.into()]
			)?;
			handle.into_raw();
			Ok(
				value
			)
		}
	}
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input, arg_1: ::rustier_runtime::js_call::Input, arg_2: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2(
		env,[__rustier_input(
			env, arg_0
		)?,
		__rustier_input(
			env, arg_1
		)?,
		__rustier_input(
			env, arg_2
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input, arg_1: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3(
		env,[__rustier_input(
			env, arg_0
		)?,
		__rustier_input(
			env, arg_1
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input, arg_1: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855(
		env,[__rustier_input(
			env, arg_0
		)?,
		__rustier_input(
			env, arg_1
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90(
		env,[__rustier_input(
			env, arg_0
		)?]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd(
	env: ::rustier_runtime::JsEnv
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd(
		env,[]
	)
}
#[unsafe(
	no_mangle
)]
pub extern "Rust" fn __rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c(
	env: ::rustier_runtime::JsEnv, arg_0: ::rustier_runtime::js_call::Input, arg_1: ::rustier_runtime::js_call::Input
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	import___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c(
		env,[__rustier_input(
			env, arg_0
		)?,
		__rustier_input(
			env, arg_1
		)?]
	)
}

unsafe extern "C" fn __rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa(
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
				let __rustier_arg_0=(
					__rustier_handle_0
				)as u8;

				let __rustier_output =(|| -> u8 {
let x: u8 = __rustier_arg_0; x
				})();
				(
					__rustier_output
				)as f64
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
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn napi_register_module_v1(
	env: __rustier_napi::napi_env, exports: __rustier_napi::napi_value
)-> __rustier_napi::napi_value{
	#[cfg(
		target_env = "msvc"
	)]
	{
		static SETUP: ::std::sync::Once = ::std::sync::Once::new();
		SETUP.call_once(
			|| ::std::mem::forget(
				unsafe{
					__rustier_napi::setup()
				}
			)
		);
	}
	let Ok(
		data
	)=(
		unsafe{
			__RustierEnvHandle::allocate_static_data(
				env, __RustierBridgeState::new()
			)
		}
	)else{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not allocate Rustier bridge state".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	};let mut function = ::std::ptr::null_mut();
	let status = unsafe{
		__rustier_napi::napi_create_function(
			env,c"__rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa".as_ptr(),74, Some(
				__rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa
			), data, &mut function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not create Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	let status = unsafe{
		__rustier_napi::napi_set_named_property(
			env, exports,c"__rustier_bd657947a82c69c342c1f125cccb222cfbade4531d19e9952c9da38c5e080aaa".as_ptr(), function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not export Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	let mut function = ::std::ptr::null_mut();
	let status = unsafe{
		__rustier_napi::napi_create_function(
			env,c"__rustier_drop_handle".as_ptr(),21, Some(
				__rustier_drop_handle
			), data, &mut function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not create Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	let status = unsafe{
		__rustier_napi::napi_set_named_property(
			env, exports,c"__rustier_drop_handle".as_ptr(), function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not export Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	let mut function = ::std::ptr::null_mut();
	let status = unsafe{
		__rustier_napi::napi_create_function(
			env,c"__rustier_bind".as_ptr(),14, Some(
				__rustier_bind
			), data, &mut function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not create Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	let status = unsafe{
		__rustier_napi::napi_set_named_property(
			env, exports,c"__rustier_bind".as_ptr(), function
		)
	};
	if status != __rustier_napi::Status::napi_ok{
		unsafe{
			__rustier_napi::napi_throw_error(
				env, ::std::ptr::null(), c"Could not export Rustier function".as_ptr()
			);
		}
		return ::std::ptr::null_mut();
	}
	exports
}
