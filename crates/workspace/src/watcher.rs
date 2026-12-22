use std::{collections::BTreeSet, fs, io};

use ra_ap_project_model::TargetKind;
use ra_ap_vfs::{
    AbsPath, AbsPathBuf,
    loader::{Directories, Entry},
};

use crate::Workspace;

#[derive(Debug, PartialEq, Eq)]
pub enum WorkspaceChange {
    Ignored,
    Unchanged,
    Source,
    Reload,
}

/// Filters filesystem events from a host watching [`Self::paths`].
pub struct WorkspaceWatcher {
    sources: Vec<Directories>,
    configs: BTreeSet<AbsPathBuf>,
    build_scripts: BTreeSet<AbsPathBuf>,
    proc_macros: BTreeSet<AbsPathBuf>,
}

impl WorkspaceWatcher {
    pub fn new(workspace: &Workspace) -> Self {
        let cargo = &workspace.cargo;
        let generated = cargo.workspace_root();
        let folders = &workspace.folders;
        let sources = folders
            .watch
            .iter()
            .filter_map(|&index| match &folders.load[index] {
                Entry::Directories(dirs) => {
                    let mut dirs = dirs.clone();
                    dirs.include.retain(|dir| {
                        !dir.starts_with(generated) && !dir.starts_with(cargo.target_directory())
                    });
                    dirs.exclude
                        .extend([generated.to_owned(), cargo.target_directory().to_path_buf()]);
                    (!dirs.include.is_empty()).then_some(dirs)
                }
                Entry::Files(_) => None,
            })
            .collect();

        let mut configs = BTreeSet::new();
        let mut build_scripts = BTreeSet::new();
        let mut proc_macros = BTreeSet::new();
        for package in cargo.packages().filter(|&pkg| cargo[pkg].is_local) {
            let package = &cargo[package];
            let dir = package.manifest.parent();
            for ancestor in std::iter::successors(Some(dir), |dir| dir.parent()) {
                for name in [
                    "Cargo.toml",
                    "Cargo.lock",
                    ".cargo/config",
                    ".cargo/config.toml",
                    "rust-toolchain",
                    "rust-toolchain.toml",
                ] {
                    let path = ancestor.join(name);
                    if !path.starts_with(generated) {
                        configs.insert(path);
                    }
                }
            }

            for &target in &package.targets {
                let target = &cargo[target];
                if target.kind == TargetKind::BuildScript {
                    build_scripts.insert(target.root.clone());
                } else if target.kind.is_proc_macro() {
                    proc_macros.insert(dir.to_path_buf());
                    proc_macros.extend(target.root.parent().map(AbsPath::to_path_buf));
                }
            }
        }

        Self {
            sources,
            configs,
            build_scripts,
            proc_macros,
        }
    }

    /// Paths for the host to watch, recursively for directories.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.sources
            .iter()
            .flat_map(|dirs| &dirs.include)
            // Ancestor configs outside the recursive source watches may also affect Cargo.
            .chain(
                self.configs
                    .iter()
                    .filter(|path| fs::metadata(path.as_str()).is_ok_and(|meta| meta.is_file())),
            )
            .map(|path| path.as_str())
    }

    /// Applies a source edit or tells the host to reload the workspace and watcher.
    pub fn update(&self, workspace: &mut Workspace, path: &str) -> io::Result<WorkspaceChange> {
        #[cfg(windows)]
        let native = path.replace('/', "\\");
        #[cfg(windows)]
        let path = native.as_str();
        let Ok(path) = AbsPathBuf::try_from(path) else {
            return Ok(WorkspaceChange::Ignored);
        };
        if self.configs.contains(&path) || self.build_scripts.contains(&path) {
            return Ok(WorkspaceChange::Reload);
        }
        if path.extension() != Some("rs")
            || !self.sources.iter().any(|dir| dir.contains_file(&path))
        {
            return Ok(WorkspaceChange::Ignored);
        }
        if self.proc_macros.iter().any(|dir| path.starts_with(dir)) {
            return Ok(WorkspaceChange::Reload);
        }

        let contents = match fs::read_to_string(path.as_str()) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        Ok(if workspace.apply_change(path, contents) {
            WorkspaceChange::Source
        } else {
            WorkspaceChange::Unchanged
        })
    }
}
