//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import assert from 'node:assert/strict'
import { bench, describe } from 'vitest'
import { rs } from 'rustier'
import { conversion, timing } from '../../bench'

conversion('String', 'hello',
  () => rs`js!(@{String::from("hello")})`,
  () => rs`js!(String; return globalThis.__rustierBenchInput).map(drop)`)

conversion('Unicode / 4 KiB', '🌱'.repeat(1024),
  () => rs`js!(@{"🌱".repeat(1024)})`,
  () => rs`js!(String; return globalThis.__rustierBenchInput).map(drop)`)

bench('Borrowed str', () => rs`js!(@{"hello"})`, timing)
bench('Borrowed Unicode × 64', () => rs`
  let text = "🌱".repeat(1024);
  for _ in 0..64 { js!(@{text.as_str()})?; }
  Ok(())
`, timing)

const echo = text => rs`let s: String = ${text}; s`
for (const length of [31, 32, 33, 511, 512, 513, 4096]) {
  const ascii = 'a'.repeat(length)
  const mixed = 'a'.repeat(length - 2) + '🌱'
  const malformed = 'a'.repeat(length - 1) + '\ud800'
  for (const [label, text] of [['ASCII', ascii], ['Astral suffix', mixed], ['Lone surrogate', malformed]]) {
    assert.equal(echo(text), text.toWellFormed())
    bench(`Round trip / ${label} / ${length} UTF-16 units`, () => echo(text), timing)
  }
}

for (const length of [63, 64, 65, 127, 128, 129, 65536, 65537]) {
  for (const suffix of ['\0', 'é', '中', '🌱', '\ud800']) {
    const text = 'x'.repeat(length) + suffix + 'tail'
    assert.equal(echo(text), text.toWellFormed())
  }
}

const sizes = process.env.RUSTIER_BENCH_EXTENDED
  ? [0, 1, 4, 8, 15, 16, 17, 32, 64, 256, 1024, 4096, 65536, 1048576]
  : [0, 8, 64, 1024, 16384]

for (const [kind, pattern] of Object.entries({
  ASCII: 'a', Latin1: 'é', BMP: '中', Astral: '🌱', Mixed: 'Hello 世界 🌱',
})) {
  for (const size of sizes) {
    if (!size && kind !== 'ASCII') continue
    // Pad with ASCII rather than splitting a Unicode scalar.
    const width = Buffer.byteLength(pattern)
    const text = pattern.repeat(Math.floor(size / width)) + 'a'.repeat(size % width)
    describe(`${kind} / ${size} UTF-8 bytes / ${text.length} UTF-16 units`, () => {
      bench('Byte length', () => rs`let s: String = ${text}; s.len() as u32`, timing)
      bench('Round trip', () => rs`let s: String = ${text}; s`, timing)
      // Amortize input decoding over identical writes; owned writes include the clone.
      bench('Borrowed × 16', () => rs`
        let s: String = ${text};
        for _ in 0..16 { js!(@{s.as_str()})?; }
        Ok(())
      `, timing)
      bench('Owned × 16', () => rs`
        let s: String = ${text};
        for _ in 0..16 { js!(@{s.clone()})?; }
        Ok(())
      `, timing)
    })
  }
}
