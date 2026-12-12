use super::*;
use crate::{codegen::fragment::Printer, ir::transport::TransportTypeRs};

impl<'db> Runtime<'db> {
    pub(super) fn js_imports(self, db: &'db dyn Db) -> Vec<&'db str> {
        let mut names: Vec<_> = self
            .js_macros(db)
            .iter()
            .map(|mac| mac.symbol(db).as_str())
            .collect();

        if self.has_js_handle_inputs(db) {
            names.push("__rustier_new_handle");
        }
        names
    }

    pub(super) fn render_js_imports(
        self,
        db: &'db dyn Db,
        backend: &TransportBackend,
        imports: &[&str],
    ) -> impl FragmentOnce {
        fragment(move |p| {
            if imports.is_empty() {
                return;
            }
            for mac in self.js_macros(db) {
                mac.render_js_callback(db).apply(p);
            }
            if matches!(backend, TransportBackend::Node(_)) {
                let imports = comma_list(imports);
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
        imports: &[&str],
        p: &mut Printer,
    ) -> Option<TransportFunction<'db>> {
        for name in imports {
            let body = match backend {
                TransportBackend::Node(_) => frag!(
                    let imports = unsafe {{ __rustier_bridge::static_data::<__RustierBridgeState>(_env.as_ref()) }}
                        .and_then(|state| state.get()).ok_or_else(::rustier::JsCallError::unbound)?;@
                    Ok(imports.{name}.call(args.map(Into::into))?.into())
                ).print(),
                TransportBackend::Wasm(_) => frag!(
                    #[link(wasm_import_module = "rustier:js")]@
                    unsafe extern "C" {{
                        fn call_{name}(args: *const u32, count: usize, failed: *mut u32) -> u32;@
                    }}@
                    let raw = args.each_ref().map(|arg| arg.as_ref().as_raw());@
                    let mut failed = 0;@
                    let result = ::rustier::JsValue::from(unsafe {{ __rustier_bridge::from_raw(call_{name}(raw.as_ptr(), N, &mut failed)) }});@
                    if failed == 0 {{ Ok(result) }} else {{ Err(::rustier::JsCallError::from(result)) }}
                ).print(),
            };
            frag!(
                fn import_{name}<const N: usize>(_env: ::rustier::JsEnv, args: [::rustier::JsValue; N])
                -> Result<::rustier::JsValue, ::rustier::JsCallError> {{ {body} }}@
            ).apply(p);
        }

        if imports.is_empty() || matches!(backend, TransportBackend::Wasm(_)) {
            return None;
        }
        let fields = comma_list(
            imports
                .iter()
                .map(|name| frag!({name}: __rustier_bridge::NodeFunction)),
        );
        frag!(
            struct __RustierImports {{ {fields} }}@
            type __RustierBridgeState = ::std::cell::OnceCell<__RustierImports>;@
        )
        .apply(p);
        let bind = TransportFunction::new(
            db,
            "__rustier_bind",
            vec![TransportTypeRs::JsValue; imports.len()],
            TransportTypeRs::Void,
            true,
        );
        bind.render_rs_adapter_with_body(db, backend, |env, args, p| {
            let fields = comma_list(imports.iter().zip(args).map(
                |(name, arg)| frag!({name}: __rustier_bridge::NodeFunction::bind({arg}.into())?),
            ));
            frag!((|| -> Result<(), __rustier_bridge::TransportError> {{
                let state = unsafe {{ __rustier_bridge::static_data::<__RustierBridgeState>(&{env}) }}.ok_or(
                    __rustier_bridge::TransportError::Static("Missing Rustier static data")
                )?;@
                if state.get().is_none() {{
                    let imports = __RustierImports {{ {fields} }};@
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
