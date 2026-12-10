import { execFileSync } from 'node:child_process'
import { globSync, mkdirSync, readFileSync } from 'node:fs'
import { join, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { beforeAll, expect, test } from 'vitest'
import { Server, type BackendOptions } from '../../../crates/server/dist/rustier-server.js'
import { applyEdits } from '../src/edits.ts'

const fixtures = fileURLToPath(new URL('./ui/', import.meta.url))
const rootDir = fileURLToPath(new URL('../.rustier/ui/', import.meta.url))
const repoPath = fileURLToPath(new URL('../../../', import.meta.url))
const wasmTarget = 'wasm32-unknown-unknown'
const runtimeSnapshot = 'runtime.rs'
const backends = {
  wasm: { type: 'wasm', loading: 'node-js', mem64: false },
  node: { type: 'node' },
} satisfies Record<string, BackendOptions>
type Platform = keyof typeof backends
type Output = 'abi' | 'abi_target' | 'transformed' | 'runtime' | 'mir' | 'diagnostics' | 'manifest'

const allPlatforms = Object.keys(backends) as Platform[]
const servers = new Map<Platform, Server>()

beforeAll(() => {
  mkdirSync(rootDir, { recursive: true })
  for (const platform of allPlatforms) {
    servers.set(platform, new Server({
      rootDir,
      profiles: { [platform]: { backend: backends[platform], procMacros: true } },
    }))
  }
})

function directivesFor(source: string) {
  const platforms = new Set<Platform>()
  const outputs = new Set<Output>(['diagnostics'])
  let runtimePath = `./${runtimeSnapshot}`
  let sourceType = 'js'
  const lines = source.split('\n')
  if (lines[0].startsWith('#!')) lines.shift()

  for (const line of lines) {
    const trimmed = line.trim()
    if (!trimmed) continue
    if (!trimmed.startsWith('//@')) break

    const directive = trimmed.slice(3).trim()
    switch (directive) {
      case 'abi':
      case 'abi_target':
      case 'transformed':
      case 'runtime':
      case 'mir':
      case 'manifest':
        outputs.add(directive)
        break
      case 'no_diagnostics':
        outputs.delete('diagnostics')
        break
      default:
        if (directive.startsWith('source_type:')) {
          sourceType = directive.slice('source_type:'.length).trim()
          if (!['js', 'jsx', 'ts', 'tsx'].includes(sourceType)) throw new Error(`Unknown UI source type: ${sourceType}`)
          break
        }
        if (directive.startsWith('runtime_path:')) {
          runtimePath = directive.slice('runtime_path:'.length).trim()
          if (!runtimePath) throw new Error('Empty UI runtime path')
          break
        }
        if (!directive.startsWith('platform:')) throw new Error(`Unknown UI directive: ${trimmed}`)
        for (const name of directive.slice('platform:'.length).split(',')) {
          const platform = name.trim()
          if (!Object.hasOwn(backends, platform)) {
            throw new Error(`Unknown UI platform: ${JSON.stringify(platform)}`)
          }
          platforms.add(platform as Platform)
        }
    }
  }
  return { platforms: platforms.size ? [...platforms] : allPlatforms, outputs, runtimePath, sourceType }
}

function emitMir(bridge: string, platform: Platform): string {
  const output = join(bridge, 'bridge.mir')
  const target = platform === 'wasm' ? ['--target', wasmTarget] : []
  execFileSync('cargo', [
    'rustc', '--quiet', '--release', '--crate-type', 'rlib', ...target, '--', `--emit=mir=${output}`,
  ], { cwd: bridge, stdio: 'pipe' })
  const mir = readFileSync(output, 'utf8')

  // Keep the optimized macro exports, not the bridge helpers or pre-inlining closure bodies.
  const exports = mir.match(/^fn __rustier_[0-9a-f]{64}\([\s\S]*?^}/gm) ?? []
  const description = platform === 'wasm' ? wasmTarget : 'Node.js host'
  return [`// Optimized MIR for ${description} macro exports`, ...exports].join('\n\n')
}

const cases = globSync('**/*.js', {
  cwd: fixtures,
  exclude: allPlatforms.map(platform => `**/${platform}/transformed.js`),
}).sort()

test.each(cases)('%s', async (fixture) => {
  const source = readFileSync(join(fixtures, fixture), 'utf8').replaceAll('\r\n', '\n')
  const name = fixture.split(sep).join('/').slice(0, -'.js'.length)
  const snapshotDir = `./ui/${name}`
  const { platforms, outputs, runtimePath, sourceType } = directivesFor(source)
  const id = `${name}.${sourceType}`
  expect(outputs.size, 'fixture must request at least one output').toBeGreaterThan(0)

  const actual = new Map<string, string>()
  const diagnostics = new Map<Platform, string>()
  for (const platform of platforms) {
    const server = servers.get(platform)!
    server.reset(platform)
    if (outputs.has('transformed')) {
      const { edits } = server.transformModule(platform, id, source, runtimePath)
      const transformed = applyEdits(source, id, edits.map(({ start, end, text }) => [start, end, text]))
      actual.set(`${platform}/transformed.js`, transformed?.code ?? source)
    } else {
      server.setModule(platform, id, source)
    }
    if (outputs.has('diagnostics')) {
      diagnostics.set(platform, server.check(platform).map(text => text.trimEnd()).join('\n\n'))
    }
    if (outputs.has('runtime')) {
      actual.set(`${platform}/${runtimeSnapshot}`, server.renderJsFfi(platform, `./bridge.${platform}`))
    }
    if (outputs.has('abi') || outputs.has('abi_target')) {
      actual.set(`${platform}/abi.target.rs`, server.renderModuleAbi(platform, id))
    }
    if (outputs.has('abi') || outputs.has('mir') || outputs.has('manifest')) {
      const bridge = server.writeBridge(platform)
      if (outputs.has('abi')) {
        actual.set(`${platform}/abi.rs`, readFileSync(join(bridge, 'lib.rs'), 'utf8'))
      }
      if (outputs.has('manifest')) {
        const manifest = readFileSync(join(bridge, 'Cargo.toml'), 'utf8')
        actual.set(`${platform}/Cargo.toml`, manifest.replaceAll(JSON.stringify(repoPath).slice(1, -1), '<repo>/'))
      }
      if (outputs.has('mir')) actual.set(`${platform}/mir.txt`, emitMir(bridge, platform))
    }
  }

  const [first, ...remaining] = diagnostics.values()
  if (remaining.length && remaining.every(text => text === first)) {
    actual.set('diagnostics.txt', first)
  } else {
    for (const [platform, text] of diagnostics) {
      actual.set(`${platform}/diagnostics.txt`, text)
    }
  }

  for (const [output, contents] of actual) {
    const text = contents.trimEnd()
    await expect(text ? `${text}\n` : '').toMatchFileSnapshot(`${snapshotDir}/${output}`)
  }
}, 120_000)
