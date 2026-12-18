use std::{collections::BTreeMap, path::Path};

use rustier_compiler::{
    codegen::manifest::Dependency,
    ir::{
        js::{JsFile, JsProgram},
        runtime::{Repr, Runtime},
    },
};
use rustier_workspace::{Workspace, WorkspaceOpts};

fn shape(ty: &Repr) -> String {
    match ty {
        Repr::Scalar(name) => name.to_string(),
        Repr::UnitEnum(name, variants) => format!("UnitEnum<{name}, {}>", variants.join(", ")),
        Repr::Vec(item) => format!("Vec<{}>", shape(item)),
        Repr::Set(item) => format!("Set<{}>", shape(item)),
        Repr::Map(key, value) => format!("Map<{}, {}>", shape(key), shape(value)),
        Repr::Option(item) => format!("Option<{}>", shape(item)),
        Repr::Array(item, n) => format!("[{}; {n}]", shape(item)),
        Repr::Tuple(fields) => format!(
            "({})",
            fields.iter().map(shape).collect::<Vec<_>>().join(", ")
        ),
        Repr::Object(fields) | Repr::Positional(fields) | Repr::Tagged(_, fields) => {
            let fields = fields
                .iter()
                .map(|(key, ty)| format!("{key}: {}", shape(ty)))
                .collect::<Vec<_>>()
                .join(", ");
            match ty {
                Repr::Tagged(tag, _) => format!("Tagged<{tag}, {fields}>"),
                Repr::Positional(_) => format!("[{fields}]"),
                _ => format!("{{ {fields} }}"),
            }
        }
    }
}

/// One Cargo graph and proc-macro server for all fixtures. Each file has its own
/// probe so an import from another fixture cannot accidentally make it reachable.
#[test]
fn rust_ui() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let runtime = root.join("../rustier");
    let workspace = Workspace::load(WorkspaceOpts {
        tmp_path: root.join("target/rust-ui"),
        dependency_crates: BTreeMap::from([
            (
                "rustier".into(),
                Dependency::Path {
                    path: runtime.display().to_string(),
                    features: vec![],
                },
            ),
            (
                "ui-dependency".into(),
                Dependency::Path {
                    path: root.join("tests/ui").display().to_string(),
                    features: vec![],
                },
            ),
        ]),
        features: vec![],
        target: None,
        env: BTreeMap::new(),
    })
    .unwrap();

    workspace.with_db(|db, program| {
        for (name, source) in [
            ("generics", include_str!("ui/generics.rs")),
            ("dispatch", include_str!("ui/dispatch.rs")),
            ("reachability", include_str!("ui/reachability.rs")),
            ("implicit", include_str!("ui/implicit.rs")),
            ("shapes", include_str!("ui/shapes.rs")),
        ] {
            let body =
                format!("import {{ rs, env }} from 'rustier'; rs`{source}\nentry(${{env}})`;");
            let file = JsFile::new(db, format!("{name}.js"), body);
            let runtime = Runtime::new(db, JsProgram::new(db, vec![file]), program);
            let errors = runtime.check(db);
            if let Some(error) = errors.first() {
                panic!(
                    "{name}: {}",
                    error
                        .render(rustier_compiler::diag::Theme::UnicodeNoColor)
                        .unwrap()
                );
            }
            let imports = runtime.imports(db);
            let mut actual = Vec::new();
            for binding in &imports.bindings {
                let Some((tag, _)) = binding.body(db).split_once('(') else {
                    continue;
                };
                if !tag.starts_with("ui_") {
                    continue;
                }
                if let Some(signatures) = imports.signatures.get(binding) {
                    for signature in signatures {
                        let inputs = signature
                            .inputs
                            .iter()
                            .map(shape)
                            .collect::<Vec<_>>()
                            .join(", ");
                        actual.push(format!("{tag}({inputs}) -> {}", shape(&signature.output)));
                    }
                } else {
                    actual.push(format!("{tag}: generic"));
                }
            }
            actual.sort();
            let expected: Vec<_> = source
                .lines()
                .filter_map(|line| line.strip_prefix("//@ "))
                .collect();
            assert_eq!(actual, expected, "{name}");
        }
    });
}
