import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { beforeAll, expect, test } from 'vitest'
import { Server } from '../../../crates/server/dist/rustier-server.js'
import { applyEdits } from '../src/edits.ts'
import { uiBackends, uiFixtures, uiPlatforms, type Platform } from './ui-fixtures.ts'

const rootDir = fileURLToPath(new URL('../.rustier/ui/', import.meta.url))
const cases = uiFixtures().filter(fixture => !fixture.run || fixture.outputs.size > 0).map(fixture => ({
  ...fixture,
  id: `${fixture.name}.${fixture.sourceType}`,
  actual: new Map<string, string>(),
  diagnostics: new Map<Platform, string>(),
}))

beforeAll(() => {
  mkdirSync(rootDir, { recursive: true })
  for (const platform of uiPlatforms) {
    const selected = cases.filter(fixture => fixture.platforms.includes(platform))
    if (!selected.length) continue

    const server = new Server({
      rootDir,
      profiles: { [platform]: { backend: uiBackends[platform], procMacros: true } },
    })
    for (const { id, source } of selected) {
      server.setModule(platform, id, source)
    }
    for (const { id, source, outputs, runtimePath, actual, diagnostics } of selected) {
      if (outputs.has('transformed')) {
        const { edits } = server.transformModule(platform, id, source, runtimePath)
        const transformed = applyEdits(source, id, edits.map(({ start, end, text }) => [start, end, text]))
        const code = transformed?.code ?? source
        const shared = actual.get('transformed.js')
        if (shared !== undefined) expect(code, `${platform}: ${id}`).toBe(shared)
        actual.set('transformed.js', code)
      }
      if (outputs.has('diagnostics')) {
        diagnostics.set(platform, server.checkModule(platform, id).map(text => text.trimEnd()).join('\n\n'))
      }
      if (outputs.has('abi')) {
        actual.set(`${platform}/abi.rs`, server.renderModuleAbi(platform, id))
      }
    }
  }
}, 120_000)

test.each(cases.map(fixture => [fixture.file, fixture] as const))('%s', async (_file, { name, actual, diagnostics }) => {
  const [first, ...remaining] = diagnostics.values()
  if (remaining.length && remaining.every(text => text === first)) {
    actual.set('diagnostics.txt', first)
  } else {
    for (const [platform, text] of diagnostics) {
      actual.set(`${platform}/diagnostics.txt`, text)
    }
  }

  expect(actual.size, 'fixture must request at least one output').toBeGreaterThan(0)
  for (const [output, contents] of actual) {
    const text = contents.trimEnd()
    await expect(text ? `${text}\n` : '').toMatchFileSnapshot(`./ui/${name}/${output}`)
  }
})
