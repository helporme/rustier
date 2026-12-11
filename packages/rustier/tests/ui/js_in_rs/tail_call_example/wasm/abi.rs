#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rustier_dfb15f1cd47c7a586050a9d919d5cffda4b980dec46fdfe786fd305f66ce32a0(
    __rustier_raw_0: f64,
) -> u32 {
    let __rustier_handle_0 = __rustier_raw_0;

    let __rustier_output = {
        let __rustier_env =
            ::rustier_runtime::JsEnv::from(unsafe { __RustierEnvHandle::from_raw(0) });
        #[allow(unused_imports)]
        use rustier::{
            FromJs, JsCallError, JsEnv, JsMacro, JsValue, JsValueType, RsValueHandle, ToJs,
        };
        #[allow(unused_imports)]
        use rustier_js_proc::__js_in_rs as js;
        let __rustier_arg_0 = (__rustier_handle_0) as u32;

        let __rustier_output = (|| -> ::std::result::Result<::rustier_runtime::JsValue, _> {
            let input: u32 = __rustier_arg_0;
            js!(return [@{input}, @{input}])
        })();
        __rustier_output
            .map(|__rustier_output| {
                ::rustier_runtime::transport::JsValueHandle::from(__rustier_output)
            })
            .map_err(|error| {
                let error: ::std::boxed::Box<dyn::std::error::Error + Send + Sync + 'static> =
                    error.into();
                ::rustier_runtime::transport::TransportError::Dynamic(error.to_string())
            })
    };

    let __rustier_output = match __rustier_output {
        Ok(value) => value,
        Err(error) => {
            unsafe { __RustierEnvHandle::from_raw(0) }.set_error(error);
            return ::std::default::Default::default();
        }
    };
    __rustier_output.into_raw()
}
