//@ platform: wasm, wasm64, node
//@ no_diagnostics
//@ run

import { bench } from 'vitest'
import { env, rs } from 'rustier'
import { timing } from '../../bench'

const object = { x: 1, method() { return this.x } }
const callback = (a = 1, b = 2) => a + b
bench('Loop control × 64', () => rs`
  for i in 0..64u32 { std::hint::black_box(i); }
`, timing)
bench('Empty × 64', () => rs`
  for _ in 0..64 { js!()?; }
  Ok(())
`, timing)
bench('Return u32 × 64', () => rs`
  for _ in 0..64 { std::hint::black_box(js!(u32; return 42)?); }
  Ok(())
`, timing)
bench('Pass u32 × 64', () => rs`
  for i in 0..64u32 { js!(@{i})?; }
  Ok(())
`, timing)
bench('Identity u32 × 64', () => rs`
  for i in 0..64u32 { std::hint::black_box(js!(u32; return @{i})?); }
  Ok(())
`, timing)
bench('Pass handle × 64', () => rs`
  let obj: JsValue = ${object};
  for _ in 0..64 { js!(@{obj.clone()})?; }
  Ok(())
`, timing)
bench('Read property × 64', () => rs`
  let obj: JsValue = ${object};
  for _ in 0..64 { std::hint::black_box(js!(u32; return @{obj.clone()}.x)?); }
  Ok(())
`, timing)
bench('Write property × 64', () => rs`
  let obj: JsValue = ${object};
  for i in 0..64u32 { js!(@{obj.clone()}.x = @{i})?; }
  Ok(())
`, timing)
bench('Method × 64', () => rs`
  let obj: JsValue = ${object};
  for _ in 0..64 { std::hint::black_box(js!(u32; return @{obj.clone()}.method())?); }
  Ok(())
`, timing)
bench('Callback × 64', () => rs`
  let cb: JsValue = ${callback};
  for _ in 0..64 { std::hint::black_box(js!(u32; return @{cb.clone()}())?); }
  Ok(())
`, timing)
bench('Callback with arguments × 64', () => rs`
  let cb: JsValue = ${callback};
  for i in 0..64u32 { std::hint::black_box(js!(u32; return @{cb.clone()}(@{i}, @{i}))?); }
  Ok(())
`, timing)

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
  ...timing,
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
