//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { rs } from 'rustier'
import { conversion } from '../../bench'

conversion('i64', -(1n << 63n), () => rs`js!(@{i64::MIN})`, () => rs`js!(i64; return globalThis.__rustierBenchInput).map(drop)`)
conversion('u64', (1n << 64n) - 1n, () => rs`js!(@{u64::MAX})`, () => rs`js!(u64; return globalThis.__rustierBenchInput).map(drop)`)
conversion('i128', -(1n << 127n), () => rs`js!(@{i128::MIN})`, () => rs`js!(i128; return globalThis.__rustierBenchInput).map(drop)`)
conversion('u128', (1n << 128n) - 1n, () => rs`js!(@{u128::MAX})`, () => rs`js!(u128; return globalThis.__rustierBenchInput).map(drop)`)
conversion('isize', -1n, () => rs`js!(@{-1isize})`, () => rs`js!(isize; return globalThis.__rustierBenchInput).map(drop)`)
conversion('usize', 1n, () => rs`js!(@{1usize})`, () => rs`js!(usize; return globalThis.__rustierBenchInput).map(drop)`)
