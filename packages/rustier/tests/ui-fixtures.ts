import { globSync, readFileSync } from 'node:fs'
import { join, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import type { BackendOptions } from '../../../crates/server/dist/rustier-server.js'

const fixtures = fileURLToPath(new URL('./ui/', import.meta.url))
export const runtimeSnapshot = 'runtime.rs'
export const uiBackends = {
  wasm: { type: 'wasm', loading: 'node-js', mem64: false },
  wasm64: { type: 'wasm', loading: 'node-js', mem64: true },
  node: { type: 'node' },
} satisfies Record<string, BackendOptions>
export type Platform = keyof typeof uiBackends
export const uiPlatforms = Object.keys(uiBackends) as Platform[]
const defaultPlatforms: Platform[] = ['wasm', 'node']

type Output = 'abi' | 'abi_target' | 'transformed' | 'runtime' | 'mir' | 'diagnostics' | 'manifest'

function directivesFor(source: string) {
  const platforms = new Set<Platform>()
  const outputs = new Set<Output>(['diagnostics'])
  let runtimePath = `./${runtimeSnapshot}`
  let sourceType = 'js'
  let run = false
  let requiresResizableWasmMemory = false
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
      case 'run':
        run = true
        break
      case 'requires_resizable_wasm_memory':
        requiresResizableWasmMemory = true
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
          if (!Object.hasOwn(uiBackends, platform)) {
            throw new Error(`Unknown UI platform: ${JSON.stringify(platform)}`)
          }
          platforms.add(platform as Platform)
        }
    }
  }
  return {
    platforms: platforms.size ? [...platforms] : defaultPlatforms,
    outputs, runtimePath, sourceType, run, requiresResizableWasmMemory,
  }
}

export function uiFixtures() {
  return globSync('**/*.js', {
    cwd: fixtures,
    exclude: uiPlatforms.map(platform => `**/${platform}/transformed.js`),
  }).sort().map(fixture => {
    const path = join(fixtures, fixture)
    const source = readFileSync(path, 'utf8').replaceAll('\r\n', '\n')
    const file = fixture.split(sep).join('/')
    const name = file.slice(0, -'.js'.length)
    return { file, name, path, source, ...directivesFor(source) }
  })
}
