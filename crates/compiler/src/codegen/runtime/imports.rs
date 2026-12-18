use super::*;
use crate::ir::runtime::{Repr, Signature};
use crate::{codegen::fragment::Printer, ir::transport::TransportTypeRs};

pub struct JsImport<'a> {
    pub name: &'a str,
    pub count: usize,
    pub signatures: Vec<&'a Signature>,
}

impl Signature {
    fn node_buffer(&self) -> bool {
        !self.inputs.iter().any(Repr::contains_value)
            && self.inputs.iter().any(|r| match r {
                Repr::Scalar(_) => false,
                Repr::Vec(item) => !matches!(
                    **item,
                    Repr::Scalar(
                        "i8" | "u8" | "i16" | "u16" | "i32" | "u32" | "i64" | "u64" | "f32" | "f64"
                    )
                ),
                _ => true,
            })
    }

    fn node_output(&self) -> bool {
        !matches!(self.output, Repr::Scalar(_))
    }
}

impl JsImport<'_> {
    fn wasm_call(&self, index: usize, signature: &Signature) -> impl FragmentOnce {
        let name = self.name;
        let flat = signature.flattened();
        let params = fragment(move |p| {
            if let Some(fields) = flat {
                for (i, ty) in fields.into_iter().enumerate() {
                    let ty = match ty {
                        "JsValue" | "char" => "u32",
                        "bool" => "u8",
                        ty => ty,
                    };
                    frag!(, a_{i}: {ty}).apply(p);
                }
            } else {
                frag!(, ptr: *const u8, len: usize).apply(p);
            }
        });
        let args = fragment(move |p| {
            if let Some(fields) = signature.flattened() {
                for _ in fields {
                    frag!(, __rustier_bridge::scalar(&mut _input)?).apply(p);
                }
            } else {
                frag!(, _input.as_ptr(), _input.len()).apply(p);
            }
        });
        let reply = fragment(move |p| {
            if signature.output.fixed_output() {
                frag!(__rustier_bridge::Reply::Written).apply(p);
            } else {
                let variant = if signature.output.contains_value() {
                    "Value"
                } else {
                    "Buffer"
                };
                frag!(__rustier_bridge::Reply::{variant}(unsafe {{ __rustier_bridge::from_raw(raw) }}.into())).apply(p);
            }
        });

        frag!(
            #[link(wasm_import_module = "rustier:js")]@
            unsafe extern "C" {{
                fn direct_{index}_{name}(failed: *mut u32, output: *mut u8{params}) -> u32;@
            }}@
            let mut failed = 0;@
            let raw = unsafe {{ direct_{index}_{name}(&mut failed, _output.as_mut_ptr(){args}) }};@
            if failed != 0 {{
                let error: ::rustier::JsValue = unsafe {{ __rustier_bridge::from_raw(raw) }}.into();@
                return Err(error.into());@
            }}@
            Ok({reply})
        )
    }
}

impl<'db> Runtime<'db> {
    pub fn js_imports(self, db: &'db dyn Db, backend: &TransportBackend) -> Vec<JsImport<'db>> {
        let signatures = &self.imports(db).signatures;
        self.js_macros(db)
            .iter()
            .map(|mac| JsImport {
                name: mac.symbol(db),
                count: mac.input_count(db),
                signatures: signatures
                    .get(mac)
                    .into_iter()
                    .flatten()
                    .filter(|sig| {
                        if sig.output.contains_value() && sig.output != Repr::Scalar("JsValue") {
                            return false;
                        }
                        match backend {
                            TransportBackend::Node(_) => sig.node_buffer() || sig.node_output(),
                            TransportBackend::Wasm(_) => true,
                        }
                    })
                    .collect(),
            })
            .collect()
    }

    pub(super) fn render_js_imports(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
        imports: &[JsImport<'_>],
    ) -> impl FragmentOnce {
        fragment(move |p| {
            if imports.is_empty() {
                return;
            }
            for mac in self.js_macros(db) {
                mac.render_js_callback(db).apply(p);
            }
            if matches!(backend, TransportBackend::Node(_)) {
                let imports = fragment(|p| {
                    for import in imports {
                        let name = import.name;
                        frag!({name},@).apply(p);
                        for sig in &import.signatures {
                            let inputs = fragment(|p| {
                                if sig.node_buffer() {
                                    let types = comma_list(sig.inputs.iter().map(Repr::javascript));
                                    frag!([{ types }]).apply(p);
                                } else {
                                    "null".apply(p);
                                }
                            });
                            let output = sig.node_output().then(|| sig.output.javascript());
                            frag!(__rustier_record_callback({name}, {inputs}, {output}),@).apply(p);
                        }
                    }
                });
                let exports = comma_list(
                    self.rs_macros(db)
                        .iter()
                        .filter(|site| site.is_compilable(db))
                        .map(|site| site.symbol(db)),
                )
                .print();
                frag!(
                    if (__rustier_exports.__rustier_facade) {{
                        ({{ {&exports} }} = __rustier_exports.__rustier_facade);@
                    }} else {{
                        __rustier_exports.__rustier_bind({imports});@
                        __rustier_exports.__rustier_facade = {{ {&exports} }};@
                    }}@
                )
                .apply(p);
            }
        })
    }

    pub(super) fn render_rs_imports(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
        imports: &[JsImport<'_>],
        p: &mut Printer,
    ) -> Option<TransportFunction<'db>> {
        let mut offset = 0;
        for import in imports {
            let name = import.name;
            let fallback = fragment(|p| {
                match backend {
                    TransportBackend::Node(_) => frag!(
                        let value = unsafe {{ __rustier_import(&_env, {offset})?.call_local(args) }}?;@
                        Ok(__rustier_bridge::Reply::Value(value.into()))
                    ).apply(p),
                    TransportBackend::Wasm(_) => frag!(
                        #[link(wasm_import_module = "rustier:js")]@
                        unsafe extern "C" {{
                            fn call_{name}(failed: *mut u32, slots: *const u32) -> u32;@
                        }}@
                        let mut failed = 0;@
                        let raw = unsafe {{ call_{name}(&mut failed, args.as_ptr()) }};@
                        let value: ::rustier::JsValue = unsafe {{ __rustier_bridge::from_raw(raw) }}.into();@
                        if failed == 0 {{ Ok(__rustier_bridge::Reply::Value(value)) }} else {{ Err(value.into()) }}
                    ).apply(p),
                }
            });
            let plans = fragment(|p| {
                for (index, signature) in import.signatures.iter().enumerate() {
                    let adapter = fragment(move |p| match backend {
                        TransportBackend::Wasm(_) => frag!(__rustier_bridge::Adapter::Bytes(
                            |_env, mut _input, _output| {
                                { { import.wasm_call(index, signature) } }
                            }
                        ))
                        .apply(p),
                        TransportBackend::Node(_) => {
                            let variant = if signature.node_output() {
                                "Buffer"
                            } else {
                                "Value"
                            };
                            let function = frag!(__rustier_import(&_env, { offset + 1 + index })?);
                            if signature.node_buffer() {
                                frag!(__rustier_bridge::Adapter::Bytes(|_env, input, _| {{
                                    Ok(__rustier_bridge::Reply::{variant}({function}.call_buffer(input)?.into()))
                                }})).apply(p);
                            } else {
                                frag!(__rustier_bridge::Adapter::Values(|_env, args| {{
                                    let value = unsafe {{ {function}.call_local(args) }}?;@
                                    Ok(__rustier_bridge::Reply::{variant}(value.into()))
                                }}))
                                .apply(p);
                            }
                        }
                    });
                    frag!(
                        if _signature == ::std::any::TypeId::of::<{signature.rust_type()}>() {{
                            return ~{adapter};@
                        }}@
                    )
                    .apply(p);
                }
            });
            frag!(
                #[unsafe(no_mangle)]@
                pub unsafe extern "Rust" fn ~{name}(_signature: ::std::any::TypeId) -> __rustier_bridge::Adapter {{
                    unsafe fn fallback(_env: ::rustier::JsEnv, args: &[__rustier_bridge::Slot])
                    -> Result<__rustier_bridge::Reply, ::rustier::JsError> {{ {fallback} }}@
                    {plans}
                    __rustier_bridge::Adapter::Values(fallback)
                }}@
            ).apply(p);
            offset += 1 + import.signatures.len();
        }

        if imports.is_empty() || matches!(backend, TransportBackend::Wasm(_)) {
            return None;
        }
        frag!(
            type __RustierBridgeState = ::std::cell::OnceCell<[__rustier_bridge::NodeFunction; {offset}]>;@
            fn __rustier_import(env: &::rustier::JsEnv, i: usize) -> Result<&__rustier_bridge::NodeFunction, ::rustier::JsError> {{
                let imports = unsafe {{ __rustier_bridge::static_data::<__RustierBridgeState>(env.as_ref()) }}
                    .and_then(|state| state.get()).ok_or_else(::rustier::JsError::unbound)?;@
                Ok(&imports[i])
            }}@
        )
        .apply(p);
        let bind = TransportFunction::new(
            db,
            "__rustier_bind",
            vec![TransportTypeRs::JsValue; offset],
            TransportTypeRs::Void,
            true,
        );
        bind.render_rs_adapter_with_body(db, backend, |env, args, p| {
            let fields = comma_list(args.iter().map(|arg| frag!(__rustier_bridge::NodeFunction::bind({arg}.into())?)));
            frag!((|| -> Result<(), __rustier_bridge::TransportError> {{
                let state = unsafe {{ __rustier_bridge::static_data::<__RustierBridgeState>(&{env}) }}.ok_or(
                    __rustier_bridge::TransportError::Static("Missing Rustier static data")
                )?;@
                if state.get().is_none() {{
                    let imports = [{fields}];@
                    let _ = state.set(imports);@
                }}@
                Ok(())
            }})())
            .apply(p)
        })
        .apply(p);
        Some(bind)
    }
}
