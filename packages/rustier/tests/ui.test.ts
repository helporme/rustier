import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { beforeAll, expect, test } from 'vitest'
import { Server } from '../../../crates/server/dist/rustier-server.js'
import { applyEdits } from '../src/edits.ts'
import { runtimeSnapshot, uiBackends, uiFixtures, uiPlatforms, type Platform } from './ui-fixtures.ts'

const rootDir = fileURLToPath(new URL('../.rustier/ui/', import.meta.url))
const repoPath = fileURLToPath(new URL('../../../', import.meta.url))
const servers = new Map<Platform, Server>()

beforeAll(() => {
  mkdirSync(rootDir, { recursive: true })
  for (const platform of uiPlatforms) {
    servers.set(platform, new Server({
      rootDir,
      profiles: { [platform]: { backend: uiBackends[platform], procMacros: true } },
    }))
  }
})

function emitMir(bridge: string, platform: Platform): string {
  const output = join(bridge, 'bridge.mir')
  const wasmTarget = platform === 'node' ? undefined
    : platform === 'wasm64' ? 'wasm64-unknown-unknown' : 'wasm32-unknown-unknown'
  const target = wasmTarget ? ['--target', wasmTarget] : []
  if (platform === 'wasm64') target.push('-Zbuild-std=std,panic_abort')
  execFileSync('cargo', [
    'rustc', '--quiet', '--release', '--crate-type', 'rlib', ...target, '--', `--emit=mir=${output}`,
  ], { cwd: bridge, stdio: 'pipe' })
  const mir = readFileSync(output, 'utf8')

  // Keep the optimized macro exports, not the bridge helpers or pre-inlining closure bodies.
  const exports = mir.match(/^fn __rustier_[0-9a-f]{64}\([\s\S]*?^}/gm) ?? []
  const description = wasmTarget ?? 'Node.js host'
  return [`// Optimized MIR for ${description} macro exports`, ...exports].join('\n\n')
}

const cases = uiFixtures().map(fixture => [fixture.file, fixture] as const)

test.each(cases)('%s', async (_file, { name, source, platforms, outputs, runtimePath, sourceType }) => {
  const snapshotDir = `./ui/${name}`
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
      actual.set(`${platform}/${runtimeSnapshot}`, server.renderJsFfi(platform, `./bridge.${uiBackends[platform].type}`))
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
