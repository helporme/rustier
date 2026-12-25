use super::records::number_layout;
use super::*;
use crate::ir::runtime::{Repr, Signature};
use crate::{codegen::fragment::Printer, ir::transport::TransportTypeRs};
use rustier_js_syntax::JsOutput;

pub struct JsImport<'a> {
    pub name: &'a str,
    pub count: usize,
    pub output: JsOutput,
    pub signatures: Vec<&'a Signature>,
}

impl Repr {
    pub(crate) fn needs_record_codec(&self) -> bool {
        match self {
            Self::Scalar(_) => false,
            Self::Vec(item) => !matches!(**item, Self::Scalar(ty)
                if number_layout(ty).is_some() || matches!(ty, "i64" | "u64")),
            _ => true,
        }
    }
}

impl Signature {
    fn node_buffer(&self) -> bool {
        !self.inputs.iter().any(Repr::contains_value)
            && self.inputs.iter().any(Repr::needs_record_codec)
    }

    fn node_output(&self) -> bool {
        !matches!(self.output, Repr::Scalar(_)) && !self.keep_value()
    }

    pub(in crate::codegen) fn keep_value(&self) -> bool {
        !self.output.contains_scalar("Self")
            && self.inputs.iter().any(|ty| ty.contains_scalar("Self"))
    }

    fn node_fields(&self) -> Option<Vec<&'static str>> {
        if !self.node_buffer() {
            return None;
        }
        let fields = self.flattened()?;
        (fields.len() <= 8 && fields.iter().all(|ty| number_layout(ty).is_some())).then_some(fields)
    }
}

impl JsImport<'_> {
    fn node_adapter(&self, offset: usize, signature: Option<&Signature>) -> impl FragmentOnce {
        fragment(move |p| {
            let function = frag!(__rustier_import(&_env, { offset })?);
            let packed = signature.filter(|s| s.node_buffer());
            let reply = fragment(|p| match self.output {
                JsOutput::Discard => frag!(
                    unsafe {{ {function}.discard_local(args) }}?;@
                    Ok(__rustier_bridge::Reply::Written)
                )
                .apply(p),
                JsOutput::Value => {
                    let variant = match signature {
                        Some(s) if packed.is_none() && matches!(s.output, Repr::UnitEnum(..)) => {
                            "Index"
                        }
                        Some(s) if s.node_output() => "Buffer",
                        _ => "Value",
                    };
                    frag!(Ok(__rustier_bridge::Reply::{variant}(
                        unsafe {{ {function}.call_scoped(_scope, args) }}?
                    )))
                    .apply(p);
                }
            });
            let Some(sig) = packed else {
                frag!(__rustier_bridge::Adapter::Values(|_env, _scope, args| {{ {reply}@ }}))
                    .apply(p);
                return;
            };
            let fields = sig.node_fields();
            let args = fragment(move |p| {
                if let Some(fields) = fields {
                    if !fields.is_empty() {
                        frag!(let mut input = input;@).apply(p);
                    }
                    let slots = comma_list(fields.into_iter().map(|ty| {
                        frag!(_scope.number(__rustier_bridge::scalar::<{ ty }>(&mut input)?.into()))
                    }));
                    frag!(let args = &[{ slots }];@).apply(p);
                } else {
                    frag!(
                        let mut slots = [::std::ptr::null_mut(); 8];@
                        let args = _scope.record_args(input, &mut slots)?;@
                    )
                    .apply(p);
                }
            });
            frag!(__rustier_bridge::Adapter::Bytes(|_env, _scope, input| {{
                {args}@
                {reply}
            }}))
            .apply(p);
        })
    }

    fn wasm_adapter(&self, plan: Option<(usize, &Signature)>) -> impl FragmentOnce {
        let name = || {
            fragment(move |p| match plan {
                Some((index, _)) => frag!(direct_{index}_{self.name}).apply(p),
                None => frag!(call_{self.name}).apply(p),
            })
        };
        let signature = plan.map(|(_, sig)| sig);
        let output = signature.map(|sig| &sig.output);
        let flat = signature.and_then(Signature::flattened);
        let arity = flat.as_ref().map(Vec::len);
        let direct = arity.and_then(|_| output?.wasm_result(self.output));
        let inline =
            flat.is_some() && output.is_some_and(|ty| !ty.fixed_output() && !ty.contains_value());
        let keep_value = signature.is_none_or(|s| s.output.contains_value() || s.keep_value());
        let params = fragment(move |p| {
            if let Some(fields) = flat {
                for (i, ty) in fields.into_iter().enumerate() {
                    frag!(, a_{i}: {ty}).apply(p);
                }
            } else if plan.is_some() {
                frag!(, ptr: *const u8, len: usize).apply(p);
            } else {
                frag!(, slots: *const u32).apply(p);
            }
        });
        let args = fragment(move |p| {
            if let Some(count) = arity {
                for _ in 0..count {
                    frag!(, __rustier_bridge::scalar(&mut _input)?).apply(p);
                }
            } else if plan.is_some() {
                frag!(, _input.as_ptr(), _input.len()).apply(p);
            } else {
                frag!(, _input.as_ptr()).apply(p);
            }
        });
        let reply = fragment(move |p| match direct {
            Some("f32" | "f64") => frag!(raw.to_bits() as u64).apply(p),
            Some(_) => frag!(raw as u64).apply(p),
            None if inline => {
                let (overflow, size) = match output {
                    Some(Repr::Scalar("String")) => (
                        "Value",
                        "4 + __rustier_bridge::scalar::<u32>(&mut &_output[..])? as usize",
                    ),
                    _ => ("Buffer", "_output[_output.len() - 1] as usize"),
                };
                frag!(if raw == 0 {{
                    __rustier_bridge::Reply::Prefix({size})
                }} else {{
                    __rustier_bridge::Reply::{overflow}(unsafe {{ __rustier_bridge::SysValue::from_raw(raw - 1) }}.into())
                }}).apply(p);
            }
            None if self.output == JsOutput::Discard
                || (!keep_value && output.is_some_and(Repr::fixed_output)) =>
            {
                frag!(__rustier_bridge::Reply::Written).apply(p);
            }
            None => {
                let kind = if keep_value { "Value" } else { "Buffer" };
                frag!(__rustier_bridge::Reply::{kind}(unsafe {{ __rustier_bridge::SysValue::from_raw(raw) }}.into())).apply(p);
            }
        });

        let buffered = plan.is_some() && direct.is_none();
        let out_ptr = buffered.then_some(frag!(, output: *mut u8));
        let dst = buffered.then_some(frag!(, _output.as_mut_ptr()));
        let capacity = inline.then_some(frag!(, capacity: usize));
        let len = inline.then_some(frag!(, _output.len()));
        let error = if direct.is_some() {
            "failed - 1"
        } else {
            "raw"
        };
        let result = direct.unwrap_or("u32");

        let call = frag!(
            #[link(wasm_import_module = "rustier:js")]@
            unsafe extern "C" {{
                fn ~{name()}(failed: *mut u32{out_ptr}{capacity}{params}) -> {result};@
            }}@
            let mut failed = 0;@
            let raw = unsafe {{ {name()}(&mut failed{dst}{len}{args}) }};@
            if failed != 0 {{
                let error: ::rustier::JsRef = unsafe {{ __rustier_bridge::SysValue::from_raw({error}) }}.into();@
                return Err(error.into());@
            }}@
            Ok({reply})
        );

        let (adapter, args) = match (plan, direct) {
            (None, _) => ("Values", "_env, _input"),
            (_, Some(_)) => ("Scalars", "mut _input"),
            _ => ("Bytes", "_env, mut _input, _output"),
        };
        frag!(__rustier_bridge::Adapter::{adapter}(|{args}| {{ {call} }}))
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
                output: mac.output(db),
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
                            if let Some(fields) = sig.node_fields() {
                                let params = comma_list((0..fields.len()).map(|i| frag!(a_ { i })));
                                let index = std::cell::Cell::new(0);
                                let args =
                                    comma_list(sig.inputs.iter().map(|ty| ty.expanded(&index)));
                                let call = frag!({ name }({ args }));
                                if sig.node_output() {
                                    frag!((type => ({params}) => __rustier_encode(type, {call}))({sig.output.javascript()}),@).apply(p);
                                } else {
                                    frag!(({params}) => {call},@).apply(p);
                                }
                                continue;
                            }
                            let inputs = fragment(|p| {
                                if sig.node_buffer() {
                                    let types = comma_list(sig.inputs.iter().map(Repr::javascript));
                                    frag!([{ types }]).apply(p);
                                } else {
                                    "null".apply(p);
                                }
                            });
                            let output = sig.node_output().then(|| sig.output.javascript());
                            if !sig.node_buffer() && matches!(sig.output, Repr::UnitEnum(..)) {
                                frag!((type => (...args) => type.convert({name}(...args)))({output}),@).apply(p);
                            } else {
                                frag!(__rustier_record_callback({name}, {inputs}, {output}),@)
                                    .apply(p);
                            }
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
            let fallback = fragment(|p| match backend {
                TransportBackend::Node(_) => import.node_adapter(offset, None).apply(p),
                TransportBackend::Wasm(_) => import.wasm_adapter(None).apply(p),
            });
            let plans = fragment(|p| {
                for (index, signature) in import.signatures.iter().enumerate() {
                    let adapter = fragment(move |p| match backend {
                        TransportBackend::Wasm(_) => {
                            import.wasm_adapter(Some((index, signature))).apply(p);
                        }
                        TransportBackend::Node(_) => {
                            import
                                .node_adapter(offset + 1 + index, Some(signature))
                                .apply(p);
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
                    {plans}
                    {fallback}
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
                let imports = unsafe {{ env.as_ref().static_data::<__RustierBridgeState>() }}
                    .and_then(|state| state.get()).ok_or_else(|| ::rustier::JsError::new(
                        "Rustier imports have not been bound for this environment"
                    ))?;@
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
            let fields = comma_list(args.iter().map(|arg| {
                frag!(__rustier_bridge::NodeFunction::bind(
                    { arg }.retain().into()
                )?)
            }));
            frag!((|| -> Result<(), __rustier_bridge::TransportError> {{
                let state = unsafe {{ {env}.static_data::<__RustierBridgeState>() }}.ok_or(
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
