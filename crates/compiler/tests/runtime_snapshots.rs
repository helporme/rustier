use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_parser::Parser;
use oxc_span::SourceType;
use rustier_compiler::{
    codegen::{TransportBackend, TransportBackendNode, TransportBackendWasm, WasmImport},
    diag::Theme,
    ir::{
        js::{JsFile, JsProgram},
        runtime::Runtime,
    },
};

#[path = "../src/test_common.rs"]
mod common;

fn snapshot(name: &str, body: &str, render: impl Fn(syn::File, &str, &str) -> (String, String)) {
    let source = format!("import {{ rs }} from 'rustier';\n\n{}", body.trim());
    let (db, rs) = common::database();
    let file = JsFile::new(&db, "/input.mjs", &source);
    let program = JsProgram::new(&db, vec![file]);

    ra_ap_hir::attach_db(&db, || {
        let module = file.module(&db);
        let [macro_] = module.macros(&db).as_slice() else {
            panic!("{name} must exercise exactly one rs macro");
        };
        let runtime = Runtime::new(&db, program, rs);
        let symbol = runtime.lower_rs(&db, *macro_).symbol(&db);
        let diagnostics = runtime.check(&db);
        assert!(
            diagnostics.is_empty(),
            "{}",
            diagnostics
                .iter()
                .map(|diag| diag.render(Theme::UnicodeNoColor).unwrap())
                .collect::<Vec<_>>()
                .join("\n")
        );

        let caller = runtime.render_transformed(&db, module, "./runtime.mjs".into());
        insta::with_settings!({
            snapshot_path => "snapshots/runtime",
            prepend_module_to_snapshot => false,
        }, {
            for (suffix, backend) in [
                (
                    "wasm",
                    TransportBackend::Wasm(TransportBackendWasm {
                        mem64: false,
                        import: WasmImport::Fetch,
                    }),
                ),
                ("node", TransportBackend::Node(TransportBackendNode)),
            ] {
                let rust = runtime.render_rs_ffi(&db, &backend);
                let js = runtime.render_js_ffi(&db, &backend, &format!("./bridge.{suffix}"));
                let (rust, js) = render(syn::parse_file(&rust).unwrap(), &js, symbol);
                let output = format!(
                    "# Input\n\n```js\n{source}\n```\n\n\
                     # Transformed caller\n\n```js\n{caller}\n```\n\n\
                     # Generated Rust\n\n```rust\n{rust}```\n\n\
                     # Generated runtime.mjs\n\n```js\n{}\n```",
                    js.trim_end(),
                );

                insta::assert_snapshot!(format!("{name}.{suffix}"), output);
            }
        });
    });
}

fn adapters(mut rust: syn::File, js: &str, symbol: &str) -> (String, String) {
    rust.items
        .retain(|item| matches!(item, syn::Item::Fn(function) if function.sig.ident == symbol));
    assert_eq!(
        rust.items.len(),
        1,
        "expected one Rust adapter for {symbol}"
    );

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, js, SourceType::mjs()).parse();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);

    let js = parsed
        .program
        .body
        .iter()
        .find_map(|stmt| {
            let Statement::ExportNamedDeclaration(export) = stmt else {
                return None;
            };
            let Some(Declaration::FunctionDeclaration(function)) = &export.declaration else {
                return None;
            };
            (function.id.as_ref()?.name.as_str() == symbol).then(|| export.span.source_text(js))
        })
        .unwrap_or_else(|| panic!("missing JavaScript adapter for {symbol}"));

    (prettyplease::unparse(&rust), js.to_owned())
}

#[test]
fn numbers() {
    for type_ in [
        "i8", "i16", "i32", "u8", "u16", "u32", "f32", "f64", "usize", "i64", "u64", "i128", "u128",
    ] {
        snapshot(
            &format!("runtime_{type_}"),
            &format!("export const {type_} = input => rs`let value: {type_} = ${{input}}; value`;"),
            adapters,
        );
    }
}

#[test]
fn values() {
    for (name, source) in [
        (
            "runtime_string",
            "export const string = input => rs`let value: std::string::String = ${input}; value`;",
        ),
        (
            "runtime_bool",
            "export const bool = input => rs`let value: bool = ${input}; !value`;",
        ),
        (
            "runtime_interpolation",
            "export const interpolation = input => rs`${input}`;",
        ),
        (
            "runtime_multiple_inputs",
            "export const multipleInputs = (first, second) => rs`let left = ${first}; let right = ${second}; let _ = left; right`;",
        ),
        (
            "runtime_js_multiple_inputs",
            "export const firstInput = (first, second) => rs`let first = ${first}; let second = ${second}; first`;",
        ),
        (
            "runtime_js_input_checks",
            "export const inputChecks = (unit, number, value) => rs`let _: () = ${unit}; let _: f64 = ${number}; ${value}`;",
        ),
        (
            "runtime_constant",
            "export const constant = () => rs`10.0f64`;",
        ),
        (
            "runtime_js_no_inputs",
            "export const noInputs = () => rs`()`;",
        ),
        (
            "runtime_multiline_literal",
            r##"export const multiline = () => rs`let _ = r#"first
second"#;`;"##,
        ),
    ] {
        snapshot(name, source, adapters);
    }
}

#[test]
fn handles() {
    for (name, source) in [
        (
            "runtime_handle_create",
            r#"
export const makeVec = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    value
`;
"#,
        ),
        (
            "runtime_handle_borrow",
            r#"
export const length = handle => rs`
    let value: &std::vec::Vec<u32> = ${handle};
    value.len() as u32
`;
"#,
        ),
        (
            "runtime_handle_borrow_mut",
            r#"
export const push = (handle, input) => rs`
    let value: &mut std::vec::Vec<u32> = ${handle};
    value.push(${input});
`;
"#,
        ),
        (
            "runtime_handle_take",
            r#"
export const takeLength = handle => rs`
    let value: std::vec::Vec<u32> = ${handle};
    value.len() as u32
`;
"#,
        ),
    ] {
        snapshot(name, source, adapters);
    }
}

#[test]
fn explicit_env() {
    snapshot(
        "runtime_env",
        r#"
import { env } from 'rustier';

export const makeNumber = () => rs`let env: JsEnv = ${env}; env.new_number(42.0)`;
"#,
        adapters,
    );
}

#[test]
fn vec_to_js() {
    snapshot(
        "runtime_vec_to_js",
        r#"
import { env } from 'rustier';

export const array = input => rs`
    let mut value = std::vec::Vec::<u32>::new();
    value.push(${input});
    value.to_js(${env}).unwrap()
`;
"#,
        adapters,
    );
}

#[test]
fn typed_array() {
    snapshot(
        "runtime_typed_array",
        r#"
import { alloc, free } from 'rustier';

const bytes = alloc('u8', 8);
rs`let bytes: JsValue = ${bytes}; bytes.discard();`;
free(bytes);
"#,
        |mut rust, js, symbol| {
            rust.items.retain(|item| {
                matches!(
                    item,
                    syn::Item::Fn(function) if function.sig.ident == symbol
                        || function.sig.ident == "__rustier_alloc_array_bytes"
                        || function.sig.ident == "__rustier_free_array_bytes"
                )
            });

            let (_, adapter) = adapters(rust.clone(), js, symbol);
            let buffers = js
                .split_once("const __rustier_array_types")
                .unwrap()
                .1
                .split_once(&adapter)
                .unwrap()
                .0;
            (
                prettyplease::unparse(&rust),
                format!("const __rustier_array_types{buffers}{adapter}"),
            )
        },
    );
}

#[test]
fn js_bridge() {
    snapshot(
        "js_bridge",
        r#"
export const makePair = input => rs`
    let value: u32 = ${input};
    js!(return [@{value}, @{std::vec::Vec::<u32>::new()}]).unwrap()
`;
"#,
        |rust, js, _| (prettyplease::unparse(&rust), js.to_owned()),
    );
}
