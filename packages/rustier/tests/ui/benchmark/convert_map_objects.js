//@ run
//@ abi

import { bench } from 'vitest'
import { env, rs } from 'rustier'

const roundTrip = input => rs`
  #[derive(rustier::FromJs, rustier::ToJs)]
  struct Item {
    id: u32,
    active: bool,
    label: String,
  }

  let value: JsValue = ${input};
  std::collections::HashMap::<u32, Item>::from_js(value)?.to_js(${env})
`

for (const length of [64, 4096, 16384]) {
  const input = new Map(Array.from({ length }, (_, id) => [id, { id, active: id % 2 === 0, label: `item${id}` }]))
  bench(`Map of objects ↔ HashMap<u32, Item> (${length} items)`, () => roundTrip(input))
}
