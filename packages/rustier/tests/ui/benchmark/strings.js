//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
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
