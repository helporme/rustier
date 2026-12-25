import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'

// Format copies, never the working tree. Include new source files and count
// identical fixtures separately, but not prose, manifests, locks or assets.
const files = execFileSync('git', [
  'ls-files', '-coz', '--exclude-standard', '--', 'crates', 'packages',
], { encoding: 'utf8' }).split('\0').filter(file =>
  /(\.(rs|[cm]?[jt]sx?|svelte|css|html|sh)|\/Dockerfile)$/.test(file) && existsSync(file))
const cwd = mkdtempSync(join(tmpdir(), 'rustier-loc-'))
try {
  for (const file of files) {
    const type = file.endsWith('.js') && readFileSync(file, 'utf8').match(/^\/\/@ source_type: (tsx?|jsx)$/m)
    const copy = join(cwd, type ? file + '.' + type[1] : file)
    mkdirSync(dirname(copy), { recursive: true })
    copyFileSync(file, copy)
  }
  // The negative parser fixture contains a deliberately invalid Rust token.
  const rust = files.filter(f => f.endsWith('.rs') && !f.endsWith('/handy-crate/src/nested_rs.rs'))
  execFileSync('rustfmt', [
    '--edition', '2024', '--config', 'skip_children=true',
    ...rust.map(file => join(cwd, file)),
  ], { stdio: 'inherit' })
  execFileSync(process.execPath, [
    'node_modules/prettier/bin/prettier.cjs', '--write', '--log-level', 'error',
    '--config', 'prettier.config.js', join(cwd, '**/*.{js,mjs,cjs,jsx,ts,mts,cts,tsx,svelte,css,html}'),
  ], { cwd: resolve('packages/site'), stdio: 'inherit' })
  const counts = JSON.parse(execFileSync('cloc', [
    '--quiet', '--skip-uniqueness', '--by-file', '--json', 'crates', 'packages',
  ], { cwd, encoding: 'utf8' }))
  const totals = new Map()
  for (const [file, { code, language }] of Object.entries(counts)) {
    if (!language) continue
    const project = file.split(/[\\/]/).slice(0, 2).join('/')
    totals.set(project, (totals.get(project) ?? 0) + code)
  }
  for (const [name, lines] of [...totals].sort().concat([['Total', counts.SUM.code]])) {
    console.log(name.padEnd(32), String(lines).padStart(7))
  }
} finally {
  rmSync(cwd, { recursive: true, force: true })
}
