//! Node transport backend.

use crate::{
    codegen::fragment::{FragmentOnce, FragmentPrint, Printer, frag, fragment},
    db::Db,
    ir::transport::{TransportFunction, TransportTypeRs},
};

/// Native Node-API addon transport configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct TransportBackendNode;

pub(super) fn render_transport_preamble_js(
    _node: &TransportBackendNode,
    bin_file_path: &String,
) -> impl FragmentOnce {
    // Debug formatting escapes quotes, backslashes, and control characters.
    let path = format!("{bin_file_path:?}");
    let path = if bin_file_path.starts_with("./") || bin_file_path.starts_with("../") {
        frag!(__rustier_file_url_to_path(new URL({path}, import.meta.url))).print()
    } else {
        path
    };
    frag!(
        import {{ createRequire as __rustier_create_require }} from "node:module";@
        import {{ fileURLToPath as __rustier_file_url_to_path }} from "node:url";@
        const __rustier_exports = __rustier_create_require(import.meta.url)({path});@
    )
}

pub(super) fn render_transport_preamble_rs() -> impl FragmentOnce {
    frag!(
        #[allow(unused_imports)]@
        use ::rustier::abi as __rustier_bridge;@
        use __rustier_bridge::napi_sys as __rustier_napi;@
    )
}

pub(super) fn render_buffers_js() -> impl FragmentOnce {
    frag!(
        const __rustier_alloc_buffer = (type, count) => __rustier_exports.__rustier_buffer_alloc(type.kind, count);@
        const __rustier_free_buffer = buffer => __rustier_exports.__rustier_buffer_free(buffer);@
    )
}

fn buffer_exports(db: &dyn Db) -> [TransportFunction<'_>; 2] {
    [
        TransportFunction::new(
            db,
            "__rustier_buffer_alloc",
            vec![TransportTypeRs::F64; 2],
            TransportTypeRs::JsRef,
            true,
        ),
        TransportFunction::new(
            db,
            "__rustier_buffer_free",
            vec![TransportTypeRs::JsValue],
            TransportTypeRs::Void,
            true,
        ),
    ]
}

pub(super) fn render_registration<'db>(
    db: &'db dyn Db,
    bind_imports: Option<TransportFunction<'db>>,
    functions: impl IntoIterator<Item = TransportFunction<'db>>,
) -> String {
    let state = match bind_imports {
        Some(_) => frag!(
            let Ok(data) = (unsafe {{ __rustier_bridge::SysEnv::allocate_static_data(env, __RustierBridgeState::new()) }}) else {{
                unsafe {{ __rustier_napi::napi_throw_error(env, ::std::ptr::null(), c"Could not allocate Rustier bridge state".as_ptr()); }}@
                return ::std::ptr::null_mut();@
            }};@
        ).print(),
        None => frag!(let data = ::std::ptr::null_mut();@).print(),
    };
    let exports = fragment(|p| {
        for function in functions
            .into_iter()
            .chain(bind_imports)
            .chain(buffer_exports(db))
        {
            let name = function.symbol(db);
            let name_literal = format!("c{name:?}");
            let name_literal = name_literal.as_str();
            let length = name.len();
            frag!(
                let mut function = ::std::ptr::null_mut();@
                let status = unsafe {{
                    __rustier_napi::napi_create_function(env, {name_literal}.as_ptr(), {length}, Some({name}), data, &mut function)
                }};@
                if status != __rustier_napi::Status::napi_ok {{
                    unsafe {{ __rustier_napi::napi_throw_error(env, ::std::ptr::null(), c"Could not create Rustier function".as_ptr()); }}@
                    return ::std::ptr::null_mut();@
                }}@
                let status = unsafe {{
                    __rustier_napi::napi_set_named_property(env, exports, {name_literal}.as_ptr(), function)
                }};@
                if status != __rustier_napi::Status::napi_ok {{
                    unsafe {{ __rustier_napi::napi_throw_error(env, ::std::ptr::null(), c"Could not export Rustier function".as_ptr()); }}@
                    return ::std::ptr::null_mut();@
                }}@
            ).apply(p);
        }
    });
    frag!(
        #[unsafe(no_mangle)]@
        pub unsafe extern "C" fn napi_register_module_v1(
            env: __rustier_napi::napi_env,
            exports: __rustier_napi::napi_value
        ) -> __rustier_napi::napi_value {{
            #[cfg(target_env = "msvc")]@
            {{
                static SETUP: ::std::sync::Once = ::std::sync::Once::new();@
                SETUP.call_once(|| ::std::mem::forget(unsafe {{ __rustier_napi::setup() }}));@
            }}@
            {state}
            {exports}
            exports
        }}
    )
    .print()
}

impl TransportBackendNode {
    pub(super) fn render_buffers_rs(&self, db: &dyn Db) -> impl FragmentOnce {
        let [alloc, free] = buffer_exports(db);
        let map_error = frag!(
            .map_err(|error| __rustier_bridge::TransportError::Dynamic(::rustier::JsError::from(error).to_string()))
        );
        let alloc = self.render_rs_adapter_with_body(alloc, db, |env, args, p| {
            let [kind, count] = args else { unreachable!() };
            frag!(
                __rustier_bridge::allocate_buffer({env}, {kind}~as u32, {count}~as usize)
                    .map(Into::<::rustier::JsRef>::into){&map_error}
            )
            .apply(p);
        });
        let free = self.callback(
            free,
            db,
            frag!(
                if let Err(error) = unsafe {{
                    __rustier_bridge::free_local_buffer(__rustier_env_handle, __rustier_args[0].as_raw())
                }}{map_error} {{
                    __rustier_env_handle.throw_error(error);@
                }}@
                ::std::ptr::null_mut()
            ),
        );
        frag!({alloc}@{free}@)
    }

    pub(super) fn render_rs_adapter_with_body<'db>(
        &self,
        function: TransportFunction<'db>,
        db: &'db dyn Db,
        render_body: impl FnOnce(&str, &[String], &mut Printer),
    ) -> String {
        use TransportTypeRs as T;

        let count = function.inputs(db).len();
        let arguments: Vec<_> = (0..count)
            .map(|index| format!("__rustier_handle_{index}"))
            .collect();
        let body = fragment(|p| render_body("__rustier_env_handle", &arguments, p));
        let unwrap = function.can_return_error(db).then(|| {
            frag!(
                let __rustier_output = match __rustier_output {{
                    Ok(value) => value,
                    Err(error) => {{
                        __rustier_env_handle.throw_error(error);@
                        return ::std::ptr::null_mut();@
                    }}
                }};@
            )
        });
        let conversions = fragment(|p| {
            for (index, &ty) in function.inputs(db).iter().enumerate() {
                let handle = &arguments[index];
                let target = ty.rust_name();
                let value = frag!(__rustier_args[{ index }]);
                match ty {
                    T::Void => frag!(let ~{handle} = ();@).apply(p),
                    T::JsValue => frag!(let ~{handle} = __rustier_bridge::borrow({value});@).apply(p),
                    T::JsRef => unreachable!(),
                    T::String => frag!(let ~{handle} = ~{value}.to_string().expect("Expected a JavaScript string");@).apply(p),
                    T::Bool | T::F64 | T::I128 | T::U128 => frag!(
                        let ~{handle} = {value}.as_{target}().expect("Expected a validated scalar");@
                    ).apply(p),
                    T::Usize | T::I64 | T::U64 => {
                        let error = format!("c\"Rustier input {index}: bigint outside {target} range\"");
                        frag!(
                            let Some({handle}) = __rustier_bridge::borrow({value}).as_{target}() else {{
                                unsafe {{ __rustier_napi::napi_throw_type_error(env, ::std::ptr::null(), {error}.as_ptr()); }}@
                                return ::std::ptr::null_mut();@
                            }};@
                        ).apply(p);
                    }
                }
            }
        });
        let ret = function.ret_type(db);
        let output = fragment(|p| match ret {
            T::String => frag!(__rustier_scope.string(&__rustier_output)).apply(p),
            T::JsValue => frag!(__rustier_bridge::raw(__rustier_output)).apply(p),
            T::JsRef => frag!(unsafe {
                { __rustier_bridge::SysValue::from(__rustier_output).into_napi_value() }
            })
            .apply(p),
            T::Void => frag!(__rustier_scope.undefined()).apply(p),
            T::Bool => frag!(__rustier_scope.boolean(__rustier_output)).apply(p),
            T::F64 => frag!(__rustier_scope.number(__rustier_output)).apply(p),
            T::Usize => frag!(__rustier_scope.u64(__rustier_output as u64)).apply(p),
            T::I64 | T::U64 | T::I128 | T::U128 => {
                frag!(__rustier_scope.{ret.rust_name()}(__rustier_output)).apply(p)
            }
        });
        self.callback(
            function,
            db,
            frag!(
                {conversions}
                let __rustier_output = {"{\n"}{body}{"\n};"}@
                {unwrap}
                {output}
            ),
        )
    }

    fn callback<'db>(
        &self,
        function: TransportFunction<'db>,
        db: &'db dyn Db,
        body: impl FragmentOnce,
    ) -> String {
        let name = function.symbol(db);
        let count = function.inputs(db).len();
        frag!(
            unsafe extern "C" fn ~{name}(
                env: __rustier_napi::napi_env,
                info: __rustier_napi::napi_callback_info
            ) -> __rustier_napi::napi_value {{
                let run = |__rustier_scope: &__rustier_bridge::HandleScope, __rustier_args: [__rustier_bridge::LocalValue; {count}]| {{
                    let __rustier_env_handle = __rustier_scope.env();@
                    {body}
                }};@
                unsafe {{ __rustier_bridge::HandleScope::callback(env, info, run) }}
            }}
        ).print()
    }

    pub(super) fn render_js_ffi_call_stmt<'db>(
        &self,
        function: TransportFunction<'db>,
        db: &'db dyn Db,
        arguments: &[String],
        result_var: &str,
    ) -> String {
        let name = function.symbol(db);
        let arguments = arguments.join(", ");
        frag!({result_var} = __rustier_exports.{name}{"("}{arguments}{");"}).print()
    }
}
