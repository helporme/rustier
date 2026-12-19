// pnpm --filter rustier bench:showcase
// Requires wasm32-unknown-unknown and cargo install wasm-bindgen-cli --version 0.2.129 --locked
import assert from 'node:assert/strict'
import { cpus } from 'node:os'
import { build } from './build.js'

const ascii = 'abcd'.repeat(1024)
const unicode = '🌱'.repeat(1024)
const prose = 'The quick brown fox jumps over the lazy dog. '.repeat(128)
const mixed = 'Hello 世界 🌱 '.repeat(64)
const small = Array.from({ length: 8 }, (_, i) => i + 0.5)
const large = Array.from({ length: 1024 }, (_, i) => i + 0.5)
const point = { x: 42, y: -7 }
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
function sample(run, expected) {
  let count = 0
  let elapsed = 0
  let value
  const start = performance.now()
  do {
    for (let i = 0; i < 128; i++) value = run()
    count += 128
    elapsed = performance.now() - start
  } while (elapsed < 20)
  assert.equal(value, expected)
  return elapsed * 1e6 / count
}

const rows = []
for (const [label, prepare, expected] of cases) {
  const runs = names.map(name => {
    const run = prepare(implementations[name])
    assert.equal(run(), expected, `${name}: ${label}`)
    sample(run, expected) // warm up
    return run
  })
  const samples = runs.map(() => [])
  for (let round = 0; round < rounds; round++) {
    for (let i = 0; i < runs.length; i++) {
      const index = (round + i) % runs.length
      samples[index].push(sample(runs[index], expected))
    }
  }
  const medians = samples.map(values => values.sort((a, b) => a - b)[Math.floor(rounds / 2)])
  rows.push([label, ...medians.map(ns => ns.toFixed(1))])
}

console.log(`Node ${process.version} · ${process.platform} ${process.arch} · ${cpus()[0].model}`)
console.log(`Release builds · median of ${rounds} batches · ns/op, lower is better\n`)
for (const row of [['Scenario', ...names], ['---', ...names.map(() => '---:')], ...rows]) {
  console.log(`| ${row.join(' | ')} |`)
}
