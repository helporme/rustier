import { resolve } from 'node:path'
import { rs } from 'rustier'
import type { WorkspaceOptions } from './workspace'
import type { ResolvedTarget } from './targets'

export type TransformResult =
  | { diagnostics: string[] }
  | { edits: [number, number, string][] }

export interface BuildOutcome {
  target: string
  binary_path?: string
  dep_info?: string
  warnings: string[]
  error?: string
}

export function hostTarget(): string {
  return rs`Ok(rustc_version::version_meta()?.host)`
}

function targetBuilds(targets: ResolvedTarget[]): string {
  return JSON.stringify(targets.map(({ target, buildDriver, features, env, release }) => ({
    target, buildDriver, features, env, release,
  })))
}

export function checkDrivers(targets: ResolvedTarget[]): void {
  const json = targetBuilds(targets)
  rs`
    use rustier_workspace::build::{check_build_drivers, TargetBuild};
    let json: String = ${json};
    let targets: Vec<TargetBuild> = serde_json::from_str(&json)?;
    check_build_drivers(&targets)?;
    Ok(())
  `
}

function createBackend(kind: ResolvedTarget['kind'], loading: ResolvedTarget['loading']): unknown {
  const wasm = kind !== 'node'
  const mem64 = kind === 'wasm64'
  return rs`
    use rustier_compiler::codegen::{
        TransportBackend, TransportBackendNode, TransportBackendWasm, WasmImport,
    };
    let loading: String = ${loading};
    if ${wasm} {
        TransportBackend::Wasm(TransportBackendWasm {
            mem64: ${mem64},
            import: match loading.as_str() {
                "web" => WasmImport::Fetch,
                "node-js" => WasmImport::NodeJs,
                "module" => WasmImport::Module,
                _ => unreachable!(),
            },
        })
    } else {
        TransportBackend::Node(TransportBackendNode)
    }
  `
}

export class Compilation {
  private workspace: unknown
  private watcher?: unknown
  private files: unknown
  private program: unknown
  private backend: unknown
  private optionsJson: string

  constructor(readonly targets: ResolvedTarget[], options: WorkspaceOptions,
    workspaceDir = resolve(options.root, '.rustier/workspace', targets[0].kind),
    watch?: (paths: string[]) => void) {
    const first = targets[0]
    this.backend = createBackend(first.kind, first.loading)
    this.optionsJson = JSON.stringify({
      tmp_path: workspaceDir,
      dependency_crates: options.crates,
      features: [...new Set(targets.flatMap(target => target.features))],
      target: first.kind === 'node' ? null : first.target,
      env: {
        CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR ?? resolve(options.root, '.rustier/workspace/target'),
        ...first.env,
      },
    })
    this.workspace = rs`
      use rustier_workspace::{Workspace, WorkspaceOpts};
      let json: String = ${this.optionsJson};
      Ok(Workspace::load(WorkspaceOpts::from_json(&json)?)?)
    `
    if (watch) {
      this.watcher = rs`
        rustier_workspace::watcher::WorkspaceWatcher::new(${this.workspace})
      `
      watch(JSON.parse(rs`
        let watcher: &rustier_workspace::watcher::WorkspaceWatcher = ${this.watcher};
        let paths: Vec<_> = watcher.paths().collect();
        serde_json::to_string(&paths).unwrap()
      `))
    }
    this.files = rs`std::collections::BTreeMap::<String, rustier_compiler::ir::js::JsFile>::new()`
    this.program = rs`
      use rustier_workspace::Workspace;
      Workspace::with_db(${this.workspace}, |db, _| rustier_compiler::ir::js::JsProgram::new(db, Vec::new()))
    `
  }

  updateWorkspace(path: string): 'ignored' | 'unchanged' | 'source' | 'reload' {
    if (!this.watcher) return 'ignored'
    return rs`
      use rustier_workspace::{Workspace, watcher::{WorkspaceChange, WorkspaceWatcher}};
      let workspace: &mut Workspace = ${this.workspace};
      let watcher: &WorkspaceWatcher = ${this.watcher};
      let path: String = ${path};
      Ok(match watcher.update(workspace, &path)? {
          WorkspaceChange::Ignored => "ignored",
          WorkspaceChange::Unchanged => "unchanged",
          WorkspaceChange::Source => "source",
          WorkspaceChange::Reload => "reload",
      }.to_owned())
    `
  }

  setProgram(sources: [string, string][]) {
    const json = JSON.stringify(sources)
    this.program = rs`
      use rustier_compiler::ir::js::{JsFile, JsProgram};
      use rustier_workspace::Workspace;
      let json: String = ${json};
      let sources: Vec<(String, String)> = serde_json::from_str(&json)?;
      Ok(Workspace::with_db(${this.workspace}, |db, _| {
          JsProgram::new(db, sources.into_iter().map(|(id, code)| JsFile::new(db, id, code)).collect())
      }))
    `
    const errors: string[] = JSON.parse(rs`
      use rustier_workspace::Workspace;
      use rustier_compiler::{diag::Theme, ir::{js::JsProgram, runtime::Runtime}};
      let program: &JsProgram = ${this.program};
      Workspace::with_db(${this.workspace}, |db, rs| {
          let errors: Vec<_> = Runtime::new(db, *program, rs).check(db).into_iter()
              .map(|diagnostic| diagnostic.render(Theme::UnicodeNoColor).unwrap()).collect();
          serde_json::to_string(&errors).unwrap()
      })
    `)
    if (errors.length) throw new Error(errors.join('\n'))
  }

  transform(path: string, content: string, runtime: string): TransformResult {
    return JSON.parse(rs`
      use rustier_workspace::Workspace;
      use rustier_compiler::{
          ir::{js::{JsProgram, JsFile}, runtime::Runtime}, diag::Theme, codegen::js_transform::edits_to_utf16,
      };
      let files: &mut std::collections::BTreeMap<String, JsFile> = ${this.files};
      let program: &JsProgram = ${this.program};
      Workspace::with_db(${this.workspace}, |db, rs| {
          let compiler = Runtime::new(db, *program, rs);
          let file = JsFile::new::<_, String, String>(db, ${path}, ${content});
          files.insert(file.module_id(db).clone(), file);
          let mut diagnostics = file.diagnostics(db);
          let module = file.module(db);
          if diagnostics.is_empty() {
              diagnostics.extend(module.macros(db).iter().flat_map(|src| compiler.source_diagnostics(db, *src)));
          }
          if !diagnostics.is_empty() {
              let messages: Vec<_> = diagnostics.iter()
                  .map(|diagnostic| diagnostic.render(Theme::UnicodeNoColor).unwrap())
                  .collect();
              return serde_json::json!({ "diagnostics": messages }).to_string();
          }
          let edits: Vec<_> = edits_to_utf16(
              file.contents(db), compiler.render_transform_edits(db, module, ${runtime}),
          ).map(|edit| (edit.start, edit.end, edit.text)).collect();
          serde_json::json!({ "edits": edits }).to_string()
      })
    `)
  }

  collectProgram(moduleIds: string[]): string[] {
    const modules = JSON.stringify(moduleIds)
    this.program = rs`
      use rustier_workspace::Workspace;
      use rustier_compiler::ir::js::{JsFile, JsProgram};
      let files: &mut std::collections::BTreeMap<String, JsFile> = ${this.files};
      let modules: String = ${modules};
      let modules: std::collections::BTreeSet<String> = serde_json::from_str(&modules)?;
      files.retain(|id, _| modules.contains(id));
      Ok(Workspace::with_db(${this.workspace}, |db, _| {
          JsProgram::new(db, files.values().copied().collect())
      }))
    `
    return JSON.parse(rs`
      use rustier_workspace::Workspace;
      use rustier_compiler::{ir::{js::JsProgram, runtime::Runtime}, codegen::runtime_exports};
      let program: &JsProgram = ${this.program};
      Workspace::with_db(${this.workspace}, |db, rs| {
          serde_json::to_string(&runtime_exports(db, Runtime::new(db, *program, rs))).unwrap()
      })
    `)
  }

  prepare(batch: unknown, outDir: string): void {
    const targets = targetBuilds(this.targets)
    rs`
      use rustier_workspace::{
          Workspace, WorkspaceOpts, build::{write_glue_crate, GlueCrate, GlueOpts, TargetBuild},
      };
      use rustier_compiler::{ir::{js::JsProgram, runtime::Runtime}, codegen::TransportBackend};
      let batch: &mut Vec<(GlueCrate, Vec<TargetBuild>)> = ${batch};
      let program: &JsProgram = ${this.program};
      let backend: &TransportBackend = ${this.backend};
      let json: String = ${this.optionsJson};
      let opts = WorkspaceOpts::from_json(&json)?;
      let out_dir: String = ${outDir};
      let targets: String = ${targets};
      let targets: Vec<TargetBuild> = serde_json::from_str(&targets)?;
      let glue = Workspace::with_db(${this.workspace}, |db, rs| {
          write_glue_crate(db, Runtime::new(db, *program, rs), GlueOpts {
              out_dir: out_dir.into(),
              backend: backend.clone(),
              dependency_crates: opts.dependency_crates,
          })
      })?;
      batch.push((glue, targets));
      Ok(())
    `
  }

  renderRuntime(binary: string, loading: ResolvedTarget['loading']): string {
    const backend = createBackend(this.targets[0].kind, loading)
    return rs`
      use rustier_workspace::Workspace;
      use rustier_compiler::{ir::{js::JsProgram, runtime::Runtime}, codegen::TransportBackend};
      let program: &JsProgram = ${this.program};
      let backend: &TransportBackend = ${backend};
      let binary: String = ${binary};
      Workspace::with_db(${this.workspace}, |db, rs| {
          Runtime::new(db, *program, rs).render_js_ffi(db, backend, &binary)
      })
    `
  }
}

export function createBatch(): unknown {
  return rs`Vec::<(rustier_workspace::build::GlueCrate, Vec<rustier_workspace::build::TargetBuild>)>::new()`
}

export function buildBatch(batch: unknown, iteration: number, concurrency: number): BuildOutcome[] {
  return JSON.parse(rs`
    use rustier_workspace::build::{self, GlueCrate, TargetBuild, BuildRequest, BatchOpts};
    let batch: &Vec<(GlueCrate, Vec<TargetBuild>)> = ${batch};
    let concurrency: u32 = ${concurrency};
    let requests: Vec<_> = batch.iter().flat_map(|(glue, targets)| {
        targets.iter().cloned().map(move |target| BuildRequest { glue, target })
    }).collect();
    let results: Vec<_> = build::build_glue_crates(&requests, BatchOpts {
        iteration: ${iteration},
        concurrency: std::num::NonZeroUsize::new(concurrency as usize).unwrap(),
    }).into_iter().map(|outcome| match outcome.result {
        Ok(artifact) => serde_json::json!({
            "target": artifact.target, "binary_path": artifact.binary_path,
            "dep_info": artifact.dep_info,
            "warnings": artifact.warnings,
        }),
        Err(error) => serde_json::json!({
            "target": outcome.target, "error": error.to_string(), "warnings": [],
        }),
    }).collect();
    serde_json::to_string(&results).unwrap()
  `)
}

export function removeIteration(outDir: string, iteration: number): void {
  rs`
    let out_dir: String = ${outDir};
    rustier_workspace::build::remove_build_iteration(std::path::Path::new(&out_dir), ${iteration})
  `
}
