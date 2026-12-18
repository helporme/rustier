import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

test('calls JavaScript from a Rust dependency using an explicit environment', () => {
  const x = 3
  expect(rs`
    handy_crate::point(${env}, ${x}, 7)
  `).toEqual({ x: 3, y: 7 })
})

test('a deferred js! runs in the current environment', () => {
  expect(rs`rustier::js!(return 10).at(${env})`).toBe(10)
})

test('env does not consume an argument or affect shadowed bindings', () => {
  const shadowed = (env: number) => rs`let n: u32 = ${env}; n`
  expect(rs`
    let x: u32 = ${rs`JsValue::from(${env}, 3u32)`};
    handy_crate::point(${env}, x, ${shadowed(7)})
  `).toEqual({ x: 3, y: 7 })
})

test('an opaque deferred call can use the environment of a JS value', () => {
  const parent = { child: {} }
  expect(rs`
    let parent: JsValue = ${parent};
    let child = rustier::js!(return @{parent}.child).at(${env}).unwrap();
    let call = handy_crate::deferred(32u32);
    call.at(child.env())
  `).toBe(32)
})
