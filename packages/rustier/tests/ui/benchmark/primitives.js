//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { rs } from 'rustier'
import { conversion } from '../../bench'

conversion('Control', undefined, () => rs`js!()`, () => rs`js!(return globalThis.__rustierBenchInput)`)
conversion('()', undefined, () => rs`js!(@{()})`, () => rs`js!(() ; return globalThis.__rustierBenchInput)`)
conversion('bool', true, () => rs`js!(@{true})`, () => rs`js!(bool; return globalThis.__rustierBenchInput)`)
conversion('char', '🌱', () => rs`js!(@{'🌱'})`, () => rs`js!(char; return globalThis.__rustierBenchInput).map(drop)`)
conversion('u8', 255, () => rs`js!(@{u8::MAX})`, () => rs`js!(u8; return globalThis.__rustierBenchInput).map(drop)`)
conversion('u16', 65535, () => rs`js!(@{u16::MAX})`, () => rs`js!(u16; return globalThis.__rustierBenchInput).map(drop)`)
conversion('u32', 4294967295, () => rs`js!(@{u32::MAX})`, () => rs`js!(u32; return globalThis.__rustierBenchInput).map(drop)`)
conversion('i8', -128, () => rs`js!(@{i8::MIN})`, () => rs`js!(i8; return globalThis.__rustierBenchInput).map(drop)`)
conversion('i16', -32768, () => rs`js!(@{i16::MIN})`, () => rs`js!(i16; return globalThis.__rustierBenchInput).map(drop)`)
conversion('i32', -2147483648, () => rs`js!(@{i32::MIN})`, () => rs`js!(i32; return globalThis.__rustierBenchInput).map(drop)`)
conversion('f32', 1.25, () => rs`js!(@{1.25f32})`, () => rs`js!(f32; return globalThis.__rustierBenchInput).map(drop)`)
conversion('f64', -2.5, () => rs`js!(@{-2.5f64})`, () => rs`js!(f64; return globalThis.__rustierBenchInput).map(drop)`)
