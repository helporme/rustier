//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench, describe } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

function compare(name, js, rust) {
  describe(name, () => {
    assert.deepEqual(rust(), js())
    bench('JavaScript', js, timing)
    bench('Rustier', rust, timing)
  })
}

for (const length of [16, 1024, 16384]) {
  const text = 'The quick brown fox 🌱 '.repeat(length)
  const points = Array.from({ length }, (_, x) => ({ x, y: (x * 37) % 251 }))
  const bytes = points.map(p => p.y)
  compare(`Word count / ${length} phrases`,
    () => text.trim().split(/\s+/).length,
    () => rs`let s: String = ${text}; s.split_whitespace().count() as u32`)
  compare(`Uppercase / ${length} phrases`,
    () => text.toUpperCase(),
    () => rs`let s: String = ${text}; s.to_uppercase()`)
  compare(`Histogram / ${length} bytes`, () => {
    const bins = Array(256).fill(0)
    for (const byte of bytes) bins[byte]++
    return bins
  }, () => rs`
    let input: Vec<u8> = ${bytes};
    let mut bins = vec![0u32; 256];
    for byte in input { bins[byte as usize] += 1; }
    bins
  `)
  compare(`Filter / ${length} points`, () => {
    const out = []
    for (const { x, y } of points) if (y < 32) out.push({ x, y })
    return out
  }, () => rs`
    #[derive(Js)]
    struct Point { x: u32, y: u32 }
    let mut points: Vec<Point> = ${points};
    points.retain(|p| p.y < 32);
    points
  `)
  compare(`Bounds / ${length} points`, () => {
    let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity
    for (const { x, y } of points) {
      left = Math.min(left, x)
      top = Math.min(top, y)
      right = Math.max(right, x)
      bottom = Math.max(bottom, y)
    }
    return { left, top, right, bottom }
  }, () => rs`
    #[derive(Js)]
    struct Point { x: u32, y: u32 }
    #[derive(Js)]
    struct Bounds { left: u32, top: u32, right: u32, bottom: u32 }
    let input: Vec<Point> = ${points};
    let mut b = Bounds { left: u32::MAX, top: u32::MAX, right: 0, bottom: 0 };
    for p in input {
      b.left = b.left.min(p.x);
      b.top = b.top.min(p.y);
      b.right = b.right.max(p.x);
      b.bottom = b.bottom.max(p.y);
    }
    b
  `)
}
