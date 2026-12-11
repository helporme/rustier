//@ run

import { bench } from 'vitest'
import { rs } from 'rustier'

const input = Array.from({ length: 64 }, (_, i) => i)

bench('JS array → Vec<u32> (64 items)', () => rs`
  let input: JsValue = ${input};
  let values = Vec::<u32>::from_js(input)?;
  Ok::<u32, JsCallError>(std::hint::black_box(values).len() as u32)
`)
