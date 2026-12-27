use std::collections::BTreeMap;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Dependency {
    Path {
        path: String,
        #[serde(default)]
        features: Vec<String>,
    },
    Registry {
        version: String,
        #[serde(default)]
        features: Vec<String>,
    },
}

pub fn render_manifest(crates: &BTreeMap<String, Dependency>) -> String {
    let mut manifest = toml::toml! {
        [package]
        name = "rustier-macros"
        version = "0.0.0"
        edition = "2024"

        [lib]
        path = "lib.rs"
        crate-type = ["cdylib"]

        [dependencies.rustier]
        [workspace]
    };

    let runtime = manifest["dependencies"]["rustier"].as_table_mut().unwrap();
    #[cfg(not(feature = "local-runtime"))]
    runtime.insert(
        "version".into(),
        concat!("=", env!("CARGO_PKG_VERSION")).into(),
    );

    #[cfg(feature = "local-runtime")]
    {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("rustier");
        runtime.insert("path".into(), path.to_string_lossy().into_owned().into());
        manifest.insert(
            "patch".into(),
            toml::Table::from_iter([("crates-io".into(), manifest["dependencies"].clone())]).into(),
        );
    }

    let dependencies = manifest["dependencies"].as_table_mut().unwrap();
    for (name, dependency) in crates {
        let (key, value, features) = match dependency {
            Dependency::Path { path, features } => ("path", path, features),
            Dependency::Registry { version, features } => ("version", version, features),
        };
        let mut entry = toml::Table::from_iter([(key.into(), value.clone().into())]);
        if !features.is_empty() {
            entry.insert(
                "features".into(),
                toml::Value::Array(features.iter().cloned().map(toml::Value::String).collect()),
            );
        }
        dependencies.insert(name.clone(), toml::Value::Table(entry));
    }
    manifest.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest() {
        let manifest: toml::Table = render_manifest(&BTreeMap::from([(
            "example".into(),
            Dependency::Path {
                path: "<example-crate>".into(),
                features: vec![],
            },
        )]))
        .parse()
        .unwrap();

        assert_eq!(
            manifest["dependencies"]["example"]["path"].as_str(),
            Some("<example-crate>")
        );
        assert_eq!(manifest["dependencies"].as_table().unwrap().len(), 2);
        assert_eq!(manifest["package"]["name"].as_str(), Some("rustier-macros"));
        assert_eq!(manifest["package"]["version"].as_str(), Some("0.0.0"));
        assert_eq!(manifest["package"]["edition"].as_str(), Some("2024"));
        assert_eq!(manifest["lib"]["path"].as_str(), Some("lib.rs"));
        assert_eq!(
            manifest["lib"]["crate-type"].as_array().unwrap().as_slice(),
            [toml::Value::from("cdylib")]
        );
        assert!(manifest["workspace"].as_table().unwrap().is_empty());

        #[cfg(not(feature = "local-runtime"))]
        {
            assert!(!manifest.contains_key("patch"));
            assert_eq!(
                manifest["dependencies"]["rustier"]["version"].as_str(),
                Some(concat!("=", env!("CARGO_PKG_VERSION")))
            );
        }

        #[cfg(feature = "local-runtime")]
        {
            let path = manifest["dependencies"]["rustier"]["path"]
                .as_str()
                .unwrap();
            assert_eq!(
                manifest["patch"]["crates-io"]["rustier"]["path"].as_str(),
                Some(path)
            );
            let path = std::path::Path::new(path);
            assert!(path.is_absolute() && path.join("Cargo.toml").is_file());
            assert_eq!(path.file_name().unwrap(), "rustier");
        }
    }
}
