use ::rustier_runtime::transport::{
	JsEnvHandle as __RustierEnvHandle, JsValueHandle as __RustierValueHandle
};
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_drop_handle(
	__rustier_raw_0: usize
)->() {
let __rustier_handle_0= __rustier_raw_0;

let __rustier_output ={
unsafe{
	::rustier_runtime::rust_handles::RustHandle::drop_raw(
		__rustier_handle_0
	);
}
};

()
}#[unsafe(
	no_mangle
)]
pub extern "C" fn __rustier_alloc_array_bytes(
	len: usize
)-> usize{
	if len == 0{
		return ::std::ptr::NonNull::<u64>::dangling().as_ptr().expose_provenance();
	}let Ok(
		layout
	)= ::std::alloc::Layout::from_size_align(
		len, 8
	)else{
		return 0
	};
	(
		unsafe{
			::std::alloc::alloc_zeroed(
				layout
			)
		}
	).expose_provenance()
}
#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_free_array_bytes(
	address: usize, len: usize
){
	if len != 0{
		let layout = unsafe{
			::std::alloc::Layout::from_size_align_unchecked(
				len, 8
			)
		};
		unsafe{
			::std::alloc::dealloc(
				::std::ptr::with_exposed_provenance_mut(
					address
				), layout
			)
		};
	}
}
fn import___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn import___rustier_new_handle<const N: usize>(
	_env: ::rustier_runtime::JsEnv, args:[::rustier_runtime::JsValue; N]
)-> Result<::rustier_runtime::JsValue, ::rustier_runtime::JsCallError>{
	#[link(
		wasm_import_module = "rustier:js"
	)]
	unsafe extern "C"{
		fn call___rustier_new_handle(
			args: *const u32, count: usize, failed: *mut u32
		)-> u32;
	}
	let handles = args.map(
		__RustierValueHandle::from
	);
	let raw = handles.each_ref().map(
		__RustierValueHandle::as_raw
	);
	let mut failed = 0;
	let result = unsafe{
		__RustierValueHandle::from_raw(
			call___rustier_new_handle(
				raw.as_ptr(), N, &mut failed
			)
		)
	};
	if failed == 0{
		Ok(
			result.into()
		)
	}else{
		Err(
			::rustier_runtime::JsCallError::from(
				::rustier_runtime::JsValue::from(
					result
				)
			)
		)
	}
}
fn __rustier_input(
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

#[unsafe(
	no_mangle
)]
pub unsafe extern "C" fn __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(
	__rustier_raw_0: u32
)->() {
let __rustier_handle_0= unsafe{
	__RustierValueHandle::clone_from_raw(
		__rustier_raw_0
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

()
}
