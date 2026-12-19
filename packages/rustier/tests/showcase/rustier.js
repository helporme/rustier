import { rs } from 'rustier'

export const noop = () => rs`()`
export const constant = () => rs`42f64`
export const invert = value => rs`let x: bool = ${value}; !x`
export const rotate = value => rs`let x: u64 = ${value}; x.rotate_left(1)`
export const add = (a, b) => rs`let x: f64 = ${a}; let y: f64 = ${b}; x + y`
export const dot = (a, b, c, d, e, f, g, h) => rs`
  let a: f64 = ${a}; let b: f64 = ${b}; let c: f64 = ${c}; let d: f64 = ${d};
  let e: f64 = ${e}; let f: f64 = ${f}; let g: f64 = ${g}; let h: f64 = ${h};
  a * e + b * f + c * g + d * h
`
export const echo = text => rs`let s: String = ${text}; s`
export const bytes = text => rs`let s: String = ${text}; s.len() as f64`
export const words = text => rs`let s: String = ${text}; s.split_whitespace().count() as f64`
export const uppercase = text => rs`let s: String = ${text}; s.to_uppercase()`
export const output = size => rs`let n: f64 = ${size}; "x".repeat(n as usize)`
export const sum = input => rs`
  let x: JsValue = ${input};
  Ok(x.to::<Vec<f64>>()?.iter().sum::<f64>())
`
export const invoke = callback => rs`let cb: JsValue = ${callback}; js!(f64; return @{cb}(41))`
export const read = object => rs`let obj: JsValue = ${object}; js!(f64; return @{obj}.x)`
