import { fileURLToPath, pathToFileURL } from 'node:url'
import { normalizePath } from 'vite'
import { defineConfig, type Plugin } from 'vitest/config'
import { Server, type BackendOptions, type ProfileOptions } from '../../crates/server/dist/rustier-server.js'
import { applyEdits } from './src/edits.ts'
import { uiBackends, uiFixtures, uiPlatforms } from './tests/ui-fixtures.ts'

const crates = {
  'handy-crate': { path: fileURLToPath(new URL('./tests/e2e/handy-crate', import.meta.url)) },
}

const backends = {
  node: { type: 'node' },
  wasm32: { type: 'wasm', loading: 'node-js', mem64: false },
  wasm64: { type: 'wasm', loading: 'node-js', mem64: true },
} satisfies Record<string, BackendOptions>

const resizableWasmMemory = 'toResizableBuffer' in WebAssembly.Memory.prototype
const wasmExecArgv = process.execArgv.filter(arg => arg === '--experimental-wasm-rab-integration')
if (resizableWasmMemory) {
  const maxMiB = process.env.RUSTIER_BENCH_EXTENDED ? 256 : 32
  const rustflags = `-C link-arg=--max-memory=${maxMiB * 1024 * 1024}`
  process.env.CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS ??= rustflags
  process.env.CARGO_TARGET_WASM64_UNKNOWN_UNKNOWN_RUSTFLAGS ??= rustflags
}

function rustierTests(profile: string, options: ProfileOptions, include: (id: string) => boolean): Plugin {
  const runtime = `rustier:tests/${profile}/`
  const diags = `\0$build/diags/${profile}/`
  const server = new Server({ rootDir: process.cwd(), profiles: { [profile]: { ...options, procMacros: true } } })
  let revision = 0
  return {
    name: `rustier-tests-${profile}`,
    enforce: 'post',
    transform(code, id) {
      if (!include(id) || !code.includes('rustier')) return
      const { edits } = server.transformModule(profile, id, code, runtime + ++revision)
      if (!edits.length) return
      for (const edit of edits.reverse()) {
        code = code.slice(0, edit.start) + edit.text + code.slice(edit.end)
      }
      return code
    },
    resolveId(id, importer) {
      if (id.startsWith(runtime)) return '\0' + id
      if (id === '$build/diags') return diags + importer
    },
    load(id) {
      if (id.startsWith(diags)) return `export const rustierDiags = ${JSON.stringify(server.check(profile))}`
      if (!id.startsWith('\0' + runtime)) return
      return renderTestRuntime(server, profile, options.backend)
    },
  }
}

function renderTestRuntime(server: Server, profile: string, backend: BackendOptions) {
  const { binFfiPath, diagnostics } = server.build(profile)
  if (!binFfiPath) throw new Error(diagnostics.join('\n') || 'No Rustier test binary')
  return server.renderJsFfi(profile, backend.type === 'node' ? binFfiPath : pathToFileURL(binFfiPath).href)
}

function uiRuntime(profile: string, options: ProfileOptions, fixtures: ReturnType<typeof uiFixtures>): Plugin {
  const runtime = `rustier:tests/${profile}`
  const paths = new Map(fixtures.map(({ path, file, source }) => [normalizePath(path), { file, source }]))
  let server: Server | undefined
  let revision = 0

  return {
    name: `rustier-tests-${profile}`,
    enforce: 'pre',
    transform(code, id) {
      const fixture = paths.get(normalizePath(id))
      if (!fixture) return
      if (!server) {
        server = new Server({ rootDir: process.cwd(), profiles: { [profile]: { ...options, procMacros: true } } })
        for (const { file, source } of paths.values()) {
          server.setModule(profile, file, source)
        }
      }

      code = code.replaceAll('\r\n', '\n')
      if (code !== fixture.source) {
        fixture.source = code
        revision++
      }
      const { edits } = server.transformModule(profile, fixture.file, code, `${runtime}/${revision}`)
      return applyEdits(code, id, edits.map(({ start, end, text }) => [start, end, text]))
    },
    resolveId(id) {
      if (id.startsWith(`${runtime}/`)) return '\0' + id
    },
    load(id) {
      if (server && id.startsWith(`\0${runtime}/`)) return renderTestRuntime(server, profile, options.backend)
    },
  }
}

function uiProjects(isBenchmark: boolean) {
  const fixtures = uiFixtures().filter(fixture => fixture.file.startsWith('benchmark/') === isBenchmark
    && (isBenchmark || fixture.run))
  return uiPlatforms.flatMap(platform => {
    const backend = uiBackends[platform]
    const wasm = backend.type === 'wasm'
    const selected = fixtures.filter(fixture => fixture.platforms.includes(platform)
      && (!wasm || !fixture.requiresResizableWasmMemory || resizableWasmMemory))
    const include = selected.filter(fixture => fixture.run).map(fixture => `tests/ui/${fixture.file}`)
    if (!include.length) return []

    const name = `ui-${platform}`
    return [{
      logLevel: 'error' as const,
      resolve: { alias: [{ find: /^rustier$/, replacement: fileURLToPath(new URL('./src/index.ts', import.meta.url)) }] },
      plugins: [uiRuntime(isBenchmark ? `bench-${platform}` : name, { backend, release: isBenchmark }, selected)],
      test: {
        name,
        execArgv: wasm ? wasmExecArgv : [],
        include: isBenchmark ? [] : include,
        benchmark: { include: isBenchmark ? include : [] },
      },
    }]
  })
}

export default defineConfig(({ mode }) => {
  const isBenchmark = mode === 'benchmark'
  const runtimeProjects = uiProjects(isBenchmark)
  return {
    test: {
      maxWorkers: 1,
      fileParallelism: false,
      projects: isBenchmark ? runtimeProjects : [...Object.entries(backends).map(([name, backend]) => ({
        logLevel: 'error' as const,
        plugins: [rustierTests(name, { backend, crates }, id => id.endsWith('.test.ts'))],
        test: {
          name,
          execArgv: backend.type === 'wasm' ? wasmExecArgv : [],
          include: ['tests/e2e/*.test.ts'],
          exclude: ['tests/e2e/js-macro-invalid.test.ts'],
        },
      })), {
        test: { name: 'invalid-js', include: ['tests/e2e/js-macro-invalid.test.ts'] },
      }, {
        test: { name: 'ui', include: ['tests/ui.test.ts'] },
      }, ...runtimeProjects],
    },
  }
})
