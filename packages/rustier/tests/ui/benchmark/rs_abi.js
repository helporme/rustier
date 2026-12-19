//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
import { rs } from 'rustier'
import { timing } from '../../bench'

// No inner js! calls: measure the generated entry point itself.
const x = 42
const big = 42n
const flag = true
bench('Noop', () => rs`()`, timing)
bench('Constant', () => rs`42u32`, timing)
bench('Ok constant', () => rs`Ok(42u32)`, timing)
bench('Identity / bool', () => rs`let a: bool = ${flag}; a`, timing)
bench('Identity / f64', () => rs`let a: f64 = ${x}; a`, timing)
bench('Identity / u64', () => rs`let a: u64 = ${big}; a`, timing)
bench('Mixed', () => rs`
  let a: bool = ${flag}; let b: u32 = ${x}; let c: f64 = ${x};
  if a { b as f64 + c } else { c }
`, timing)
bench('1 u32', () => rs`let a: u32 = ${x}; a`, timing)
bench('2 u32', () => rs`let a: u32 = ${x}; let b: u32 = ${x}; a + b`, timing)
bench('4 u32', () => rs`
  let args: [u32; 4] = [${x}, ${x}, ${x}, ${x}];
  args.into_iter().sum::<u32>()
`, timing)
bench('8 u32', () => rs`
  let args: [u32; 8] = [${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}];
  args.into_iter().sum::<u32>()
`, timing)
bench('16 u32', () => rs`
  let args: [u32; 16] = [
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
  ];
  args.into_iter().sum::<u32>()
`, timing)
bench('32 u32', () => rs`
  let args: [u32; 32] = [
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
    ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x}, ${x},
  ];
  args.into_iter().sum::<u32>()
`, timing)
