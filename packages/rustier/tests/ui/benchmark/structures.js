//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { rs } from 'rustier'
import { conversion } from '../../bench'

const fields = Object.fromEntries(Array.from('abcdefghijklmnop', key => [key, 0]))
const cases = [
  ['Point', { x: 1, y: 2 }, write => rs`
    #[derive(Js)]
    struct Point { x: f64, y: f64 }
    let write: bool = ${write};
    if write { js!(@{Point { x: 1., y: 2. }}) }
    else { js!(Point; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Struct 16', fields, write => rs`
    #[derive(Default, Js)]
    struct Record {
      a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8,
      i: u8, j: u8, k: u8, l: u8, m: u8, n: u8, o: u8, p: u8,
    }
    let write: bool = ${write};
    if write { js!(@{Record::default()}) }
    else { js!(Record; return globalThis.__rustierBenchInput).map(|v| drop(std::hint::black_box(v))) }
  `],
  ['Large fixed', { a: fields, b: fields }, write => rs`
    #[derive(Default, Js)]
    struct Block {
      a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64,
      i: f64, j: f64, k: f64, l: f64, m: f64, n: f64, o: f64, p: f64,
    }
    #[derive(Default, Js)]
    struct Record { a: Block, b: Block }
    let write: bool = ${write};
    if write { js!(@{Record::default()}) }
    else { js!(Record; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Generic / dynamic', { id: 1, name: 'hello', flags: [true, undefined] }, write => rs`
    #[derive(Js)]
    struct Record<T> { id: u32, name: String, flags: Vec<Option<T>> }
    let write: bool = ${write};
    if write { js!(@{Record { id: 1, name: "hello".into(), flags: vec![Some(true), None] }}) }
    else { js!(Record<bool>; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Tagged enum', { type: 'Ready', count: 3 }, write => rs`
    #[derive(Js)]
    enum State { Idle, Ready { count: u8 } }
    let write: bool = ${write};
    if write { js!(@{State::Ready { count: 3 }}) }
    else { js!(State; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Unit enum', 'Ready', write => rs`
    #[derive(Js)]
    enum State { Idle, Ready }
    let write: bool = ${write};
    if write { js!(@{State::Ready}) }
    else { js!(State; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Recursive', { id: 1, children: [{ id: 2, children: [] }] }, write => rs`
    #[derive(Js)]
    struct Tree { id: u32, children: Vec<Self> }
    let write: bool = ${write};
    if write { js!(@{Tree { id: 1, children: vec![Tree { id: 2, children: vec![] }] }}) }
    else { js!(Tree; return globalThis.__rustierBenchInput).map(drop) }
  `],
  ['Manual validation', 42, write => rs`
    struct Count(u32);
    // SAFETY: Both directions use exactly one u32.
    unsafe impl Js for Count {
      type Repr = u32;
      fn encode(self, out: &mut rustier::Encoder) -> Result<(), JsError> {
        self.0.encode(out)
      }
      fn decode(input: &mut rustier::Decoder) -> Result<Self, JsError> {
        let n = u32::decode(input)?;
        if n == 0 { return Err(JsError::new("zero count")); }
        Ok(Count(n))
      }
    }
    let write: bool = ${write};
    if write { js!(@{Count(42)}) }
    else { js!(Count; return globalThis.__rustierBenchInput).map(drop) }
  `],
]

for (const [name, input, run] of cases) {
  conversion(name, input, () => run(true), () => run(false))
}
