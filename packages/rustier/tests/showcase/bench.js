// pnpm --filter rustier bench:showcase
// rustup target add wasm32-unknown-unknown wasm32-wasip1
// cargo install wasm-bindgen-cli --version 0.2.129 --locked
import assert from 'node:assert/strict'
import { cpus } from 'node:os'
import { readFileSync } from 'node:fs'
import { build } from './build.js'

// Valid, dense inputs only. These are end-to-end operations, not isolated
// ABI timings or comparisons of how the bindings validate malformed values.
const ascii = 'abcd'.repeat(1024)
const unicode = '🌱'.repeat(1024)
const prose = 'The quick brown fox jumps over the lazy dog. '.repeat(128)
const mixed = 'Hello 世界 🌱 '.repeat(64)
const small = Array.from({ length: 8 }, (_, i) => i + 0.5)
const large = Array.from({ length: 1024 }, (_, i) => i + 0.5)
const floats = Float64Array.from(large)
const block = Float64Array.from({ length: 65536 }, (_, i) => i + 0.5)
const point = { x: 42, y: -7 }
const points = Array.from({ length: 4096 }, (_, i) => ({ x: i + 0.5, y: 1 - i }))
const checksum = points.reduce((total, p) => total + p.x + 2 * p.y, 0)
const increment = x => x + 1

// Resolve exports before timing: native addons are plain objects, while the
// Rustier wrappers are ESM namespaces. Don't benchmark those lookup differences.
const cases = [
  ['Empty call', ({ noop }) => () => noop(), undefined],
  ['Return a number', ({ constant }) => () => constant(), 42],
  ['Invert a boolean', ({ invert }) => () => invert(true), false],
  ['Rotate 64-bit BigInt', ({ rotate }) => () => rotate(0x8000000000000015n), 43n],
  ['Add two numbers', ({ add }) => () => add(1.25, 2.5), 3.75],
  ['4D dot product', ({ dot }) => () => dot(1, 2, 3, 4, 5, 6, 7, 8), 70],
  ['Read object property', ({ read }) => () => read(point), point.x],
  ['Call JS from Rust', ({ invoke }) => () => invoke(increment), 42],
  ['Sum 8 numbers', ({ sum }) => () => sum(small), 32],
  ['Sum 1,024 numbers', ({ sum }) => () => sum(large), 524288],
  ['Copy and sum Float64Array · 8 KiB', ({ typed }) => () => typed(floats), 524288],
  ['Copy and sum Float64Array · 512 KiB', ({ typed }) => () => typed(block), 2147483648],
  ['Convert one point', ({ point: convert }) => () => convert(point), 28],
  ['Convert 4,096 points', ({ points: convert }) => () => convert(points), checksum, 1],
  ['Round trip “hello”', ({ echo }) => () => echo('hello'), 'hello'],
  ['Round trip ASCII · 4 KiB', ({ echo }) => () => echo(ascii), ascii],
  ['Round trip emoji · 4 KiB', ({ echo }) => () => echo(unicode), unicode],
  ['UTF-8 length · ASCII', ({ bytes }) => () => bytes(ascii), 4096],
  ['UTF-8 length · emoji', ({ bytes }) => () => bytes(unicode), 4096],
  ['Generate 4 KiB string', ({ output }) => () => output(4096), 'x'.repeat(4096)],
  ['Uppercase multilingual text', ({ uppercase }) => () => uppercase(mixed), mixed.toUpperCase()],
  ['Count 1,152 words', ({ words }) => () => words(prose), 1152],
]

const implementations = await build()
const names = Object.keys(implementations)
const rounds = process.env.RUSTIER_BENCH_EXTENDED ? 25 : 5

// Time batches rather than clocking each call. Check the last result after
// each batch and rotate the starting implementation to balance run order.
// Large object batches check the clock after each call instead of 128 at
// a time; all implementations still run for at least 20 ms per sample.
function sample(run, expected, batch) {
  let count = 0
  let elapsed = 0
  let value
  const start = performance.now()
  do {
    for (let i = 0; i < batch; i++) value = run()
    count += batch
    elapsed = performance.now() - start
  } while (elapsed < 20)
  assert.equal(value, expected)
  return elapsed * 1e6 / count
}

const rows = []
for (const [label, prepare, expected, batch = 128] of cases) {
  const runs = names.map(name => {
    const run = prepare(implementations[name])
    assert.equal(run(), expected, `${name}: ${label}`)
    sample(run, expected, batch) // warm up
    return run
  })
  const samples = runs.map(() => [])
  for (let round = 0; round < rounds; round++) {
    for (let i = 0; i < runs.length; i++) {
      const index = (round + i) % runs.length
      samples[index].push(sample(runs[index], expected, batch))
    }
  }
  const medians = samples.map(values => values.sort((a, b) => a - b)[Math.floor(rounds / 2)])
  rows.push([label, ...medians.map(ns => ns.toFixed(1))])
}

console.log(`Node ${process.version} · ${process.platform} ${process.arch} · ${cpus()[0].model}`)
const lock = readFileSync(new URL('./Cargo.lock', import.meta.url), 'utf8')
const versions = [...lock.matchAll(/^name = "(neon|napi|napi-derive|wasm-bindgen)"\nversion = "([^"]+)"/gm)]
console.log(versions.map(([, name, version]) => `${name} ${version}`).join(' · '))
console.log(`Release builds · median of ${rounds} batches · ns/op, lower is better\n`)
for (const row of [['Scenario', ...names], ['---', ...names.map(() => '---:')], ...rows]) {
  console.log(`| ${row.join(' | ')} |`)
}
