use std::collections::HashSet;

use crate::{
    codegen::{
        TransportBackend,
        fragment::{FragmentOnce, FragmentPrint, comma_list, doubles, frag, fragment},
        transport::{
            render_buffers_js, render_buffers_rs, render_transport_preamble_js,
            render_transport_preamble_rs, render_transport_registration_rs,
        },
    },
    db::Db,
    ir::js::{BufferBuiltin, JsModule},
    ir::runtime::{BigIntType, HandleBorrow, JsMacro, JsType, RsMacro, RsPart, RsType, Runtime},
    ir::transport::{TransportFunction, TransportTypeRs},
};

mod buffers;
mod imports;
pub use imports::JsImport;
mod records;

pub fn runtime_exports<'db>(db: &'db dyn Db, runtime: Runtime<'db>) -> Vec<String> {
    let buffer_exports = runtime.uses_buffers(db).then_some(BufferBuiltin::ALL);

    runtime
        .rs_macros(db)
        .iter()
        .filter(|macro_| macro_.is_compilable(db))
        .map(|macro_| macro_.symbol(db).clone())
        .chain(
            buffer_exports
                .into_iter()
                .flatten()
                .map(|builtin| builtin.name().to_owned()),
        )
        .collect()
}

impl<'db> Runtime<'db> {
    /// JavaScript runtime initialization and specialized macro exports.
    pub fn render_js_ffi(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
        bin_file_path: &String,
    ) -> String {
        fragment(|p| {
            let imports = self.js_imports(db, backend);
            let pointer_bytes = match backend {
                TransportBackend::Node(_) => size_of::<usize>(),
                TransportBackend::Wasm(wasm) => {
                    if wasm.mem64 {
                        8
                    } else {
                        4
                    }
                }
            };
            match backend {
                TransportBackend::Wasm(wasm)
                    if !matches!(wasm.import, crate::codegen::WasmImport::NodeJs) =>
                {
                    frag!(const __rustier_needs_descriptor = () => true;@).apply(p);
                }
                _ => {
                    frag!(
                        import {{ isProxy as __rustier_is_proxy }} from "node:util/types";@
                        const __rustier_needs_descriptor = __rustier_is_proxy;@
                    )
                    .apply(p);
                }
            }
            frag!(const __rustier_pointer_bytes = {pointer_bytes};@).apply(p);
            include_str!("runtime/records.mjs").apply(p);
            render_transport_preamble_js(backend, bin_file_path, &imports).apply(p);
            self.render_runtime_handles_preamble_js(db, backend)
                .apply(p);
            buffers::render_buffer_types(backend).apply(p);
            include_str!("runtime/buffers.mjs").apply(p);
            render_buffers_js(backend).apply(p);
            self.render_js_imports(db, backend, &imports).apply(p);
            for macro_ in self
                .rs_macros(db)
                .iter()
                .filter(|macro_| macro_.is_compilable(db))
            {
                frag!(@{macro_.render_js_ffi(db, backend)}@).apply(p);
            }
        })
        .print()
    }

    /// Rust FFI crate, including transport setup and macro exports.
    pub fn render_rs_ffi(self, db: &'db dyn Db, backend: &TransportBackend) -> String {
        fragment(|p| {
            render_transport_preamble_rs(backend).apply(p);
            self.render_runtime_handles_preamble_rs(db, backend)
                .apply(p);
            render_buffers_rs(db, backend).apply(p);
            let imports = self.js_imports(db, backend);
            let registration = self.render_rs_imports(db, backend, &imports, p);
            let macros = self
                .rs_macros(db)
                .iter()
                .copied()
                .filter(|macro_| macro_.is_compilable(db));
            render_rs_adapters(db, backend, macros.clone()).apply(p);
            render_transport_registration_rs(
                backend,
                db,
                registration,
                macros
                    .map(|mac| TransportFunction::lower(db, mac.symbol(db), mac.signature(db)))
                    .chain([TransportFunction::handle_drop(db)]),
            )
            .apply(p);
        })
        .print()
    }

    pub fn render_module_rs_adapters(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
        module: JsModule<'db>,
    ) -> String {
        let local: HashSet<_> = module
            .macros(db)
            .iter()
            .map(|src| self.lower_rs(db, *src))
            .collect();
        let macros = self
            .rs_macros(db)
            .iter()
            .copied()
            .filter(|macro_| local.contains(macro_) && macro_.is_compilable(db));

        render_rs_adapters(db, backend, macros).print()
    }

    fn render_runtime_handles_preamble_js(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
    ) -> impl FragmentOnce {
        let call = TransportFunction::handle_drop(db).render_js_ffi_call_stmt(
            db,
            backend,
            &["pointer".into()],
            "__rustier_drop_result",
        );

        frag!(
            function __rustier_drop_handle(pointer) {{
                let __rustier_drop_result;@
                {call}
            }}@
            {include_str!("runtime/handles.mjs")}@
        )
    }

    fn render_runtime_handles_preamble_rs(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
    ) -> String {
        TransportFunction::handle_drop(db).render_rs_adapter_with_body(
            db,
            backend,
            |_, arguments, p| {
                let pointer = &arguments[0];

                frag!(unsafe {
                    {
                        __rustier_bridge::RustHandle::drop_raw({ pointer });
                    }
                })
                .apply(p)
            },
        )
    }
}

fn render_rs_adapters<'db>(
    db: &'db dyn Db,
    backend: &TransportBackend,
    macros: impl Iterator<Item = RsMacro<'db>>,
) -> impl FragmentOnce {
    fragment(move |p| {
        for macro_ in macros {
            frag!(@{macro_.render_rs_ffi(db, backend)}@).apply(p);
        }
    })
}

impl<'db> JsMacro<'db> {
    fn render_js_callback(self, db: &'db dyn Db) -> impl FragmentOnce {
        let params = comma_list((0..self.input_count(db)).map(|i| frag!(__rustier_input_ { i })));
        frag!(function ~{self.symbol(db)}({params}) {{ {self.body(db)} }}@)
    }
}

impl RsType {
    pub(super) fn render(self) -> impl FragmentOnce {
        match self {
            Self::String => frag!(::std::string::String),
            Self::Bool => frag!(bool),
            Self::Void => frag!(()),
            Self::JsValue => frag!(::rustier::JsValue),
            Self::JsRef => frag!(::rustier::JsRef),
            Self::I8 => frag!(i8),
            Self::I16 => frag!(i16),
            Self::I32 => frag!(i32),
            Self::U8 => frag!(u8),
            Self::U16 => frag!(u16),
            Self::U32 => frag!(u32),
            Self::BigInt(_) => frag!({ TransportTypeRs::from(self).rust_name() }),
            Self::F32 => frag!(f32),
            Self::F64 => frag!(f64),
            Self::Convert => frag!(_),
            Self::RustHandle {
                borrow: HandleBorrow::Shared,
            } => frag!(&_),
            Self::RustHandle {
                borrow: HandleBorrow::Mutable,
            } => frag!(&mut _),
        }
    }

    fn render_from_transport(&self, value: impl FragmentOnce) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::Void
            | Self::Bool
            | Self::String
            | Self::JsValue
            | Self::F64
            | Self::BigInt(_) => value.apply(p),
            Self::JsRef => frag!({ value }.retain()).apply(p),
            Self::Convert => frag!(
                { value }
                    .to()
                    .map_err(|error| __rustier_bridge::TransportError::Dynamic(
                        error.to_string()
                    ))?
            )
            .apply(p),
            Self::RustHandle { .. } => unreachable!(),
            Self::I8 | Self::I16 | Self::I32 | Self::U8 | Self::U16 | Self::U32 | Self::F32 => {
                let target = self.render();
                frag!(({value}) as ~{target}).apply(p);
            }
        })
    }

    fn render_to_transport(&self, value: impl FragmentOnce) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::Void
            | Self::Bool
            | Self::String
            | Self::JsRef
            | Self::JsValue
            | Self::F64
            | Self::BigInt(_) => value.apply(p),
            Self::Convert => frag!(
                ::rustier::JsRef::from(__rustier_env, { value })
                    .map_err(|error| __rustier_bridge::TransportError::Dynamic(error.to_string()))
            )
            .apply(p),
            Self::RustHandle { .. } => unreachable!(),
            Self::I8 | Self::I16 | Self::I32 | Self::U8 | Self::U16 | Self::U32 | Self::F32 => {
                frag!(({ value }) as f64).apply(p)
            }
        })
    }
}

impl<'db> RsMacro<'db> {
    pub(super) fn render_body(self, db: &'db dyn Db) -> impl FragmentOnce {
        fragment(move |p| {
            p.write_unindented(|p| {
                let mut input = 0;
                for part in self.body(db) {
                    match part {
                        RsPart::Text(text) => text.apply(p),
                        RsPart::Input => {
                            frag!(__rustier_arg_ { input }).apply(p);
                            input += 1;
                        }
                        RsPart::Env => frag!(__rustier_env).apply(p),
                    }
                }
            });
        })
    }

    pub(super) fn render_result_type(self, db: &'db dyn Db) -> impl FragmentOnce {
        let value = self.ret_type(db).render();
        let error = if self.has_inferred_error_type(db) {
            frag!(_)
        } else {
            frag!(::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>)
        };

        frag!(::std::result::Result<{value}, {error}>)
    }

    fn render_rs_ffi(self, db: &'db dyn Db, backend: &TransportBackend) -> String {
        TransportFunction::lower(db, self.symbol(db), self.signature(db))
            .render_rs_adapter_with_body(db, backend, |env, arguments, p| {
                let plan = self.conversions(db);
                let ret_type = fragment(|p| {
                    if self.returns_result(db) {
                        self.render_result_type(db).apply(p);
                    } else {
                        self.ret_type(db).render().apply(p);
                    }
                });
                let conversions = fragment(|p| {
                    for (index, (type_, argument)) in
                        self.inputs(db).iter().zip(arguments).enumerate()
                    {
                        if let RsType::RustHandle { borrow } = type_ {
                            let method = match borrow {
                                HandleBorrow::Shared => "borrow",
                                HandleBorrow::Mutable => "borrow_mut",
                            };
                            let value = match borrow {
                                HandleBorrow::Shared => frag!(&*__rustier_guard_{index}),
                                HandleBorrow::Mutable => frag!(&mut *__rustier_guard_{index}),
                            };

                            frag!(
                                let __rustier_owned_{index} = unsafe {{
                                    __rustier_bridge::RustHandle::clone_from_raw({argument})
                                }};@
                                let mut __rustier_guard_{index} = __rustier_owned_{index}.{method}::<_>()
                                    .map_err(|error| __rustier_bridge::TransportError::Dynamic(error.to_string()))?;@
                                let __rustier_arg_{index} = {value};@
                            ).apply(p);
                            continue;
                        }

                        if plan.inputs.contains_key(&index) {
                            frag!(
                                let __rustier_arg_{index} = __rustier_bridge::convert(
                                    {argument}.env(), {argument}
                                ).map_err(|error| __rustier_bridge::TransportError::Dynamic(error.to_string()))?;@
                            ).apply(p);
                            continue;
                        }

                        let value = type_.render_from_transport(argument);
                        frag!(let __rustier_arg_{index} = {value};@).apply(p);
                    }
                });
                let body = fragment(|p| {
                    if self.needs_ok(db) {
                        frag!(::std::result::Result::Ok({{ {self.render_body(db)} }})).apply(p);
                    } else {
                        self.render_body(db).apply(p);
                    }
                });
                let ret = self.ret_type(db);
                let output = fragment(|p| {
                    if plan.output.is_some() {
                        frag!(
                            __rustier_bridge::convert::<_, ::rustier::JsRef>(__rustier_env, __rustier_output)
                                .map_err(|error| __rustier_bridge::TransportError::Dynamic(error.to_string()))
                        ).apply(p);
                    } else {
                        ret.render_to_transport(frag!(__rustier_output)).apply(p);
                    }
                });
                let output = fragment(|p| {
                    if self.returns_result(db) {
                        let flatten = (ret == RsType::Convert).then(|| frag!(.flatten()));
                        frag!(
                            __rustier_output
                                .map(|__rustier_output| {output})
                                .map_err(|error| {{
                                    let error: ::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static> = error.into();@
                                    __rustier_bridge::TransportError::Dynamic(error.to_string())
                                }})
                                {flatten}
                        ).apply(p);
                    } else if self.can_return_error(db) && ret != RsType::Convert {
                        frag!(Ok({output})).apply(p);
                    } else {
                        output.apply(p);
                    }
                });

                let env = (self.body(db).iter().any(|part| matches!(part, RsPart::Env))
                    || ret == RsType::Convert
                    || !self.js_macros(db).is_empty())
                .then(|| frag!(let __rustier_env = ::rustier::JsEnv::from({env});@));

                let body = frag!(
                    {env}
                    #[allow(unused_imports)]@
                    use ::rustier::prelude::*;@
                    #[allow(unused_imports)]@
                    use ::rustier::__private::__js_in_rs as js;@
                    {conversions}@
                    let __rustier_output = {"(|| -> "}{ret_type}{" {\n"}{body}{"\n})();"}@
                    {output}
                );

                if self.inputs(db).iter().any(|ty| matches!(ty, RsType::RustHandle { .. } | RsType::Convert)) {
                    frag!((|| -> ::std::result::Result<_, __rustier_bridge::TransportError> {{
                        {body}
                    }})()).apply(p)
                } else {
                    body.apply(p)
                }
            })
    }

    fn render_js_ffi(self, db: &'db dyn Db, backend: &TransportBackend) -> String {
        let transport = TransportFunction::lower(db, self.symbol(db), self.signature(db));
        let name = self.symbol(db);
        let arguments: Vec<_> = self
            .inputs(db)
            .iter()
            .enumerate()
            .map(|(index, _)| frag!(__rustier_arg_ { index }).print())
            .collect();
        let params = arguments.join(", ");
        let checks = fragment(|p| {
            for (index, (type_, argument)) in self.inputs(db).iter().zip(&arguments).enumerate() {
                let expected = match type_.js() {
                    JsType::RustHandle => {
                        let message =
                            doubles(frag!({"Rustier input "}{index}{": expected Rust handle"}));

                        frag!(
                            if (!__rustier_has_handle({argument})) {{
                                throw new TypeError({message});@
                            }}@
                        )
                        .apply(p);
                        continue;
                    }
                    JsType::String => "string",
                    JsType::Boolean => "boolean",
                    JsType::Number => "number",
                    JsType::BigInt => "bigint",
                    JsType::Undefined => {
                        let message = doubles(
                            frag!({"Rustier input "}{index}{": expected null or undefined"}),
                        );
                        frag!(
                            if ({argument} !== undefined && {argument} !== null) {{
                                throw new TypeError({message});@
                            }}@
                        )
                        .apply(p);
                        continue;
                    }
                    JsType::Any => continue,
                };
                let expected_literal = doubles(expected);
                let message_literal =
                    doubles(frag!({"Rustier input "}{index}{": expected "}{expected}));

                frag!(
                    if (typeof ~{argument} ~!== ~{expected_literal}) {{
                        throw new TypeError({message_literal});@
                    }}@
                )
                .apply(p);

                let (min, max): (i64, i64) = match type_ {
                    RsType::BigInt(kind) => {
                        let (signedness, bits) = match kind {
                            BigIntType::Usize => match backend {
                                TransportBackend::Wasm(wasm) if !wasm.mem64 => ("asUintN", 32),
                                _ => ("asUintN", 64),
                            },
                            BigIntType::I64 => ("asIntN", 64),
                            BigIntType::U64 => ("asUintN", 64),
                            BigIntType::I128 => ("asIntN", 128),
                            BigIntType::U128 => ("asUintN", 128),
                        };
                        let message = doubles(frag!(
                            {"Rustier input "}{index}{": bigint outside "}{type_.render()}{" range"}
                        ));
                        frag!(
                            if (BigInt.{signedness}({bits}, {argument}) !== {argument}) {{
                                throw new TypeError({message});@
                            }}@
                        )
                        .apply(p);
                        continue;
                    }
                    RsType::I8 => (i8::MIN.into(), i8::MAX.into()),
                    RsType::I16 => (i16::MIN.into(), i16::MAX.into()),
                    RsType::I32 => (i32::MIN.into(), i32::MAX.into()),
                    RsType::U8 => (0, u8::MAX.into()),
                    RsType::U16 => (0, u16::MAX.into()),
                    RsType::U32 => (0, u32::MAX.into()),
                    RsType::F32 => {
                        let message =
                            doubles(frag!({"Rustier input "}{index}{": number outside f32 range"}));
                        frag!(
                            if (Number.isFinite({argument}) && !Number.isFinite(Math.fround({argument}))) {{
                                throw new TypeError({message});@
                            }}@
                        )
                        .apply(p);
                        continue;
                    }
                    _ => continue,
                };
                let message = doubles(frag!(
                    {"Rustier input "}{index}{": expected integer in "}{type_.render()}{" range"}
                ));
                frag!(
                    if (!Number.isInteger({argument}) || {argument} < {min} || {argument} > {max}) {{
                        throw new TypeError({message});@
                    }}@
                )
                .apply(p);
            }
        });
        let transport_arguments: Vec<_> = self
            .inputs(db)
            .iter()
            .zip(&arguments)
            .map(|(type_, argument)| match type_.js() {
                JsType::Undefined => "undefined".into(),
                JsType::RustHandle => frag!({ argument }[" __UNSAFE_ptr"]).print(),
                JsType::Any
                | JsType::Number
                | JsType::BigInt
                | JsType::Boolean
                | JsType::String => argument.clone(),
            })
            .collect();
        let result_var = "__rustier_result";
        let call = transport.render_js_ffi_call_stmt(db, backend, &transport_arguments, result_var);
        let call = fragment(|p| {
            if transport.can_return_error(db) {
                frag!(
                    try {{
                        {call}@
                    }} catch (error) {{
                        if (error instanceof Error && error.name === "RustError" && typeof Error.captureStackTrace === "function") {{
                            Error.captureStackTrace(error, {name});@
                        }}@
                        throw error;@
                    }}
                )
                .apply(p);
            } else {
                call.apply(p);
            }
        });

        let result = match self.ret_type(db).js() {
            JsType::Undefined => "undefined".to_owned(),
            JsType::RustHandle => unreachable!(),
            JsType::Any | JsType::Number | JsType::BigInt | JsType::Boolean | JsType::String => {
                result_var.to_owned()
            }
        };

        frag!(
            export function ~{name}{"("}{params}{")"} {{
                {checks}
                let ~{result_var};@
                {call}@
                return ~{result};@
            }}
        )
        .print()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::{TransportBackendWasm, WasmImport};

    #[test]
    fn program_runtime_tracks_and_deduplicates_macros() {
        use crate::ir::js::{JsFile, JsProgram};
        use salsa::Setter;

        let (mut db, rs) = crate::test_common::database();
        let first = JsFile::new(&db, "/first.js", "import { rs } from 'rustier'; rs`${a}`;");
        let second = JsFile::new(&db, "/second.js", "import { rs } from 'rustier'; rs`${b}`;");
        let program = JsProgram::new(&db, vec![first, second]);
        let runtime = Runtime::new(&db, program, rs);
        assert_eq!(runtime.rs_macros(&db).len(), 1);
        let backend = TransportBackend::Wasm(TransportBackendWasm {
            mem64: false,
            import: WasmImport::Fetch,
        });
        let js = ra_ap_hir::attach_db(&db, || {
            runtime.render_js_ffi(&db, &backend, &"./bridge.wasm".into())
        });
        assert_eq!(js.matches("export function __rustier_").count(), 1);
        assert_eq!(js.matches("WebAssembly.instantiate(").count(), 1);
        assert!(js.contains("\"./bridge.wasm\""));
        assert!(!js.contains("export{"));

        let changed = JsFile::new(&db, "/second.js", "import { rs } from 'rustier'; rs`()`;");
        program.set_files(&mut db).to(vec![first, changed]);
        let runtime = Runtime::new(&db, program, rs);
        assert_eq!(runtime.rs_macros(&db).len(), 2);
    }
}
