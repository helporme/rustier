import { globSync, readFileSync, statSync } from 'node:fs'
import { resolve } from 'node:path'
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

function renderTestRuntime(server: Server, profile: string, backend: BackendOptions) {
  const start = performance.now()
  const { binFfiPath, diagnostics } = server.build(profile)
  if (!binFfiPath) throw new Error(diagnostics.join('\n') || 'No Rustier test binary')
  const code = server.renderJsFfi(profile, backend.type === 'node' ? binFfiPath : pathToFileURL(binFfiPath).href)
  if (profile.startsWith('bench-')) {
    const ms = (performance.now() - start).toFixed(0)
    console.info(`${profile}: build + render ${ms} ms, binary ${statSync(binFfiPath).size} B, JS ${Buffer.byteLength(code)} B`)
  }
  return code
}

type Fixture = { path: string, file: string, source: string }

// Register the complete batch before the first transform. Adding a fixture
// after the first build would otherwise invalidate the bridge for each file.
function testRuntime(profile: string, options: ProfileOptions, fixtures: Fixture[]): Plugin {
  const runtime = `rustier:tests/${profile}`
  const diags = `\0$build/diags/${profile}/`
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
    resolveId(id, importer) {
      if (id.startsWith(`${runtime}/`)) return '\0' + id
      if (id === '$build/diags') return diags + importer
    },
    load(id) {
      if (server && id.startsWith(diags)) {
        return `export const rustierDiags = ${JSON.stringify(server.checkModule(profile, id.slice(diags.length)))}`
      }
      if (server && id.startsWith(`\0${runtime}/`)) return renderTestRuntime(server, profile, options.backend)
    },
  }
}

function uiProjects(isBenchmark: boolean) {
  const allocations = !!process.env.RUSTIER_BENCH_ALLOCATIONS
  const fixtures = uiFixtures().filter(fixture => fixture.file.startsWith('benchmark/') === isBenchmark
    && (!isBenchmark || (fixture.file === 'benchmark/allocations.js') === allocations)
    && (isBenchmark || fixture.run))
  return uiPlatforms.flatMap(platform => {
    const backend = uiBackends[platform]
    const wasm = backend.type === 'wasm'
    const selected = fixtures.filter(fixture => fixture.platforms.includes(platform)
      && (!wasm || !fixture.requiresResizableWasmMemory || resizableWasmMemory))
    const include = selected.filter(fixture => fixture.run).map(fixture => `tests/ui/${fixture.file}`)
    if (!include.length) return []

    const name = `ui-${platform}`
    // The allocator probe replaces the global allocator. Keep its bridge and
    // build cache separate even when latency benchmarks run concurrently.
    const profile = allocations ? `bench-allocations-${platform}` : `bench-${platform}`
    return [{
      logLevel: 'error' as const,
      resolve: { alias: [{ find: /^rustier$/, replacement: fileURLToPath(new URL('./src/index.ts', import.meta.url)) }] },
      plugins: [testRuntime(isBenchmark ? profile : name, { backend, release: isBenchmark }, selected)],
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
  const e2e = isBenchmark ? [] : globSync('tests/e2e/*.test.ts', {
    exclude: ['tests/e2e/js-macro-invalid.test.ts'],
  }).sort().map(path => ({
    path: resolve(path),
    file: normalizePath(resolve(path)),
    source: readFileSync(path, 'utf8').replaceAll('\r\n', '\n'),
  }))
  return {
    test: {
      maxWorkers: 1,
      fileParallelism: false,
      projects: isBenchmark ? runtimeProjects : [...Object.entries(backends).map(([name, backend]) => ({
        logLevel: 'error' as const,
        plugins: [testRuntime(name, { backend, crates }, e2e)],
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
