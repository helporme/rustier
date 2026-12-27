//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench } from 'vitest'
import { rs } from 'rustier'
import { conversion, timing } from '../../bench'

conversion('Tuple', [true, 3.5],
  () => rs`js!(@{(true, 3.5f64)})`,
  () => rs`js!((bool, f64); return globalThis.__rustierBenchInput).map(drop)`)
conversion('Array', [1, 2, 3],
  () => rs`js!(@{[1u16, 2, 3]})`,
  () => rs`js!([u16; 3]; return globalThis.__rustierBenchInput).map(drop)`)
conversion('Map', new Map([[1, 2]]),
  () => rs`js!(@{std::collections::BTreeMap::from([(1u32, 2u32)])})`,
  () => rs`js!(std::collections::BTreeMap<u32,u32>; return globalThis.__rustierBenchInput).map(drop)`)
conversion('Set', new Set([1, 2]),
  () => rs`js!(@{std::collections::BTreeSet::from([1u32, 2])})`,
  () => rs`js!(std::collections::BTreeSet<u32>; return globalThis.__rustierBenchInput).map(drop)`)

const checksum = points => rs`
  #[derive(Js)]
  struct Point { x: f64, y: f64 }
  let points: Vec<Point> = ${points};
  points.iter().map(|p| p.x + p.y).sum::<f64>()
`
for (const length of [16, 17, 4096, 4097]) {
  const points = Array.from({ length }, (_, x) => ({ x, y: 1 }))
  assert.equal(checksum(points), length * (length + 1) / 2)
  bench(`Decode / ${length} points`, () => checksum(points), timing)
}

for (const length of [4, 1024]) {
  const nested = Array.from({ length }, () => [1, 2, 3])
  bench(`Decode / ${length} nested vectors`, () => rs`
    let input: JsValue = ${nested};
    input.to::<Vec<Vec<u32>>>().map(|v| std::hint::black_box(v).len() as u32)
  `, timing)
  const points = Array.from({ length }, (_, x) => ({ x, y: 1 }))
  const strings = Array.from({ length }, () => ['hello', '🌱'])
  const roundTrip = () => rs`
    #[derive(Js)]
    struct Point { x: u32, y: f64 }
    let values: Vec<Point> = ${points};
    values
  `
  assert.deepEqual(roundTrip(), points)
  bench(`Round trip / ${length} points / rs`, roundTrip, timing)
  bench(`Round trip / ${length} points / js!`, () => rs`
    #[derive(Js)]
    struct Point { x: u32, y: f64 }
    let input: JsValue = ${points};
    let values = js!(Vec<Point>; return @{input})?;
    js!(return @{values})
  `, timing)
  bench(`Round trip / ${length} nested strings`, () => rs`
    let input: JsValue = ${strings};
    let values = js!(Vec<Vec<String>>; return @{input})?;
    js!(return @{values})
  `, timing)
}
