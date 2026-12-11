import { fileURLToPath, pathToFileURL } from 'node:url'
import { normalizePath } from 'vite'
import { defineConfig, type Plugin } from 'vitest/config'
import { Server, type BackendOptions, type ProfileOptions } from '../../crates/server/dist/rustier-server.js'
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
  const rustflags = `-C link-arg=--max-memory=${32 * 1024 * 1024}`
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
      const { binFfiPath, diagnostics } = server.build(profile)
      if (!binFfiPath) this.error(diagnostics.join('\n') || 'No Rustier test binary')
      return server.renderJsFfi(profile, options.backend.type === 'node' ? binFfiPath : pathToFileURL(binFfiPath).href)
    },
  }
}

const runnableFixtures = uiFixtures().filter(fixture => fixture.run)
const runtimeProjects = uiPlatforms.flatMap(platform => {
  const selected = runnableFixtures.filter(fixture => fixture.platforms.includes(platform))
  if (!selected.length) return []

  const name = `ui-${platform}`
  const paths = new Set(selected.map(fixture => normalizePath(fixture.path)))
  return [{
    logLevel: 'error' as const,
    resolve: { alias: [{ find: /^rustier$/, replacement: fileURLToPath(new URL('./src/index.ts', import.meta.url)) }] },
    plugins: [rustierTests(name, { backend: uiBackends[platform] }, id => paths.has(normalizePath(id)))],
    test: {
      name,
      execArgv: platform === 'wasm' ? wasmExecArgv : [],
      include: selected.map(fixture => `tests/ui/${fixture.file}`),
    },
  }]
})

export default defineConfig({
  test: {
    maxWorkers: 1,
    fileParallelism: false,
    projects: [...Object.entries(backends).map(([name, backend]) => ({
      logLevel: 'error' as const,
      plugins: [rustierTests(name, { backend, crates }, id => id.endsWith('.test.ts'))],
      test: {
        name,
        execArgv: backend.type === 'wasm' ? wasmExecArgv : [],
        include: ['tests/e2e/*.test.ts'],
        exclude: [
          'tests/e2e/js-macro-invalid.test.ts',
          ...(backend.type === 'wasm' && !resizableWasmMemory ? ['tests/e2e/typed-arrays.test.ts'] : []),
        ],
      },
    })), {
      test: { name: 'invalid-js', include: ['tests/e2e/js-macro-invalid.test.ts'] },
    }, {
      test: { name: 'ui', include: ['tests/ui.test.ts'] },
    }, ...runtimeProjects],
  },
})
