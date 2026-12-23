import { execFileSync, spawnSync } from 'node:child_process'
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { WASI } from 'node:wasi'
import { instantiateAddonSync } from '@emnapi/core'
import { asyncWork, tsfn } from '@emnapi/core/plugins'
import { getDefaultContext } from '@emnapi/runtime'
import { Server } from '../../../../crates/server/dist/rustier-server.js'
import { applyEdits, rewriteImport } from '../../src/edits.ts'
import { uiBackends } from '../ui-fixtures.ts'

const require = createRequire(import.meta.url)
const cwd = import.meta.dirname
const target = 'wasm32-unknown-unknown'

function cargo(args, env = process.env) {
  execFileSync('cargo', ['build', '--locked', '--release', '--target-dir', 'target', ...args],
    { cwd, env, stdio: 'inherit' })
}

function native(feature) {
  cargo(['--features', feature])
  const lib = { darwin: 'libshowcase.dylib', linux: 'libshowcase.so', win32: 'showcase.dll' }[process.platform]
  copyFileSync(`${cwd}/target/release/${lib}`, `${cwd}/target/${feature}.node`)
  return require(`./target/${feature}.node`)
}

// Same napi-rs exports as the native addon, hosted by single-threaded WASI.
function napiWasm() {
  const wasi = 'wasm32-wasip1'
  cargo(['--target', wasi, '--features', 'node'], {
    ...process.env,
    EMNAPI_LINK_DIR: fileURLToPath(new URL(`./lib/${wasi}`, import.meta.resolve('emnapi'))),
  })
  const binary = readFileSync(`${cwd}/target/${wasi}/release/showcase.wasm`)
  const { addonModule } = instantiateAddonSync(binary, {
    context: getDefaultContext(),
    wasi: new WASI({ version: 'preview1' }),
    plugins: [asyncWork, tsfn],
    overwriteImports(imports) {
      const memory = new WebAssembly.Memory({ initial: 1024, maximum: 65536 })
      imports.env = { ...imports.env, ...imports.napi, ...imports.emnapi, memory }
      return imports
    },
    beforeInit({ instance }) {
      for (const [name, register] of Object.entries(instance.exports)) {
        if (name.startsWith('__napi_register__')) register()
      }
    },
  })
  return addonModule.exports
}

function bindgen() {
  // Match the exact wasm-bindgen version in Cargo.toml.
  const version = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).stdout?.trim()
  if (version !== 'wasm-bindgen 0.2.129') {
    throw new Error(`Found ${version || 'no wasm-bindgen CLI'}. Run: cargo install wasm-bindgen-cli --version 0.2.129 --locked`)
  }
  cargo(['--target', target])
  execFileSync('wasm-bindgen', [`target/${target}/release/showcase.wasm`, '--target', 'nodejs',
    '--out-dir', 'target', '--out-name', 'bindgen'], { cwd, stdio: 'inherit' })
  writeFileSync(`${cwd}/target/package.json`, '{"type":"commonjs"}\n')
  return require('./target/bindgen.js')
}

async function rustier(platform) {
  const backend = uiBackends[platform]
  const profile = `showcase-${platform}`
  const server = new Server({
    rootDir: cwd,
    profiles: { [profile]: { backend, release: true, procMacros: true } },
  })
  const file = 'rustier.js'
  const source = readFileSync(`${cwd}/${file}`, 'utf8')
  server.setModule(profile, file, source)
  const { edits } = server.transformModule(profile, file, source, `./${profile}-ffi.mjs`)
  const { binFfiPath, diagnostics } = server.build(profile)
  if (!binFfiPath) throw new Error(diagnostics.join('\n'))
  const ffi = server.renderJsFfi(profile, platform === 'node' ? binFfiPath : pathToFileURL(binFfiPath).href)
  const { code } = applyEdits(source, file, edits.map(({ start, end, text }) => [start, end, text]))
  writeFileSync(`${cwd}/target/${profile}-ffi.mjs`, ffi)
  writeFileSync(`${cwd}/target/${profile}.mjs`, rewriteImport(code, file, 'rustier', '../../../src/index.ts').code)
  return import(`./target/${profile}.mjs`)
}

export async function build() {
  const wasm = bindgen()
  return {
    'Rustier Node': await rustier('node'),
    Neon: native('neon'),
    'napi-rs': native('node'),
    'Rustier Wasm': await rustier('wasm'),
    'wasm-bindgen': wasm,
    'napi-rs Wasm': napiWasm(),
  }
}
