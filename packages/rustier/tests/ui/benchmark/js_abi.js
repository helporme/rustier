//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
import { env, rs } from 'rustier'
import { timing } from '../../bench'

const run = seed => rs`
  let seed: u32 = ${seed};
  for i in 0..1024u32 {
    let a = seed.wrapping_add(i);
    let b = a.rotate_left(11);
    let c = a.wrapping_mul(31);
    js!(globalThis.__rustierSum = (globalThis.__rustierSum + @{a} + @{b} + @{c}) >>> 0)?;
  }
  Ok(())
`

let seed = 0
bench('js! three u32 arguments × 1024', () => run(seed++), {
  setup() { globalThis.__rustierSum = 0 },
  teardown() { delete globalThis.__rustierSum },
})

for (const length of [15, 16, 17, 64, 65]) {
  bench(`${length} expanded u32s × 64`, () => rs`
    fn batch<const N: usize>(env: JsEnv) -> Result<(), JsError> {
      for i in 0..64u32 {
        rustier::js!(@{[i; N]}).at(env)?;
      }
      Ok(())
    }
    let length: u32 = ${length};
    let env = ${env};
    match length {
      15 => batch::<15>(env),
      16 => batch::<16>(env),
      17 => batch::<17>(env),
      64 => batch::<64>(env),
      _ => batch::<65>(env),
    }
  `, timing)
}
