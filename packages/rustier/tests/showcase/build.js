import { execFileSync, spawnSync } from 'node:child_process'
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { pathToFileURL } from 'node:url'
import { Server } from '../../../../crates/server/dist/rustier-server.js'
import { applyEdits, rewriteImport } from '../../src/edits.ts'
import { uiBackends } from '../ui-fixtures.ts'

const require = createRequire(import.meta.url)
const cwd = import.meta.dirname
const target = 'wasm32-unknown-unknown'

function cargo(...args) {
  execFileSync('cargo', ['build', '--locked', '--release', '--target-dir', 'target', ...args],
    { cwd, stdio: 'inherit' })
}

function native(feature) {
  cargo('--features', feature)
  const lib = { darwin: 'libshowcase.dylib', linux: 'libshowcase.so', win32: 'showcase.dll' }[process.platform]
  copyFileSync(`${cwd}/target/release/${lib}`, `${cwd}/target/${feature}.node`)
  return require(`./target/${feature}.node`)
}

function bindgen() {
  // Match the exact wasm-bindgen version in Cargo.toml.
  const version = spawnSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }).stdout?.trim()
  if (version !== 'wasm-bindgen 0.2.129') {
    throw new Error(`Found ${version || 'no wasm-bindgen CLI'}. Run: cargo install wasm-bindgen-cli --version 0.2.129 --locked`)
  }
  cargo('--target', target)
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
  }
}
