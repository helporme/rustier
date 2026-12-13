import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const placements = [
  {
    name: 'inline rs',
    noInputs: () => rs`js!(return "no inputs")`,
    effect: (callback: (arg: string) => number) => rs`
      let callback: JsValue = ${callback};
      let result: Result<(), JsError> = js!(@{callback}("called"));
      result
    `,
    fail: () => rs`js!(throw new Error("inline rs exception"))`,
  },
  {
    name: 'handy-crate',
    noInputs: () => rs`handy_crate::js_no_inputs().at(${env})`,
    effect: (callback: (arg: string) => number) => rs`handy_crate::js_effect(${callback}).at(${env})`,
    fail: () => rs`handy_crate::js_throw().at(${env})`,
  },
]

test('converts the same JavaScript result independently at each call site', () => {
  expect(rs`js!(return 2+2)`).toBe(4)
  expect(rs`js!(u32; return 2+2)`).toBe(4)
  expect(rs`rustier::js!(f64; return 2+2).at(${env})`).toBe(4)
  expect(() => rs`js!(String; return 2+2)`).toThrow('expected String')
  expect(rs`js!(Rs<Vec<u32>>; return 2+2).is_err()`).toBe(true)
})

test('round-trips an array by value or as an explicit opaque handle', () => {
  expect(rs`
    let items = js!(Vec<u32>; const array = {vec![1, 2, 3]}; return array)?;
    Ok(items.into_iter().sum::<u32>())
  `).toBe(6)
  expect(rs`
    let handle = js!(Rs<Vec<i8>>;
      const array = {Rs::new(vec![1, 2, 3i8])};
      return array;
    )?;
    Ok(handle.take().unwrap()[2])
  `).toBe(3)
})

for (const placement of placements) {
  test(`${placement.name}: returns a value without any inputs`, () => {
    expect(placement.noInputs()).toBe('no inputs')
  })

  test(`${placement.name}: a side-effect-only call returns unit`, () => {
    const calls: string[] = []
    expect(placement.effect(arg => calls.push(arg))).toBeUndefined()
    expect(calls).toEqual(['called'])
  })

  test(`${placement.name}: propagates JavaScript exceptions`, () => {
    expect(placement.fail).toThrow(`${placement.name} exception`)
  })
}

test('runs the selected snippet and moves owned Rust inputs', () => {
  const run = (enabled: boolean) => rs`
    let enabled: bool = ${enabled};
    if enabled {
      js!(return @{"Hello world".to_string()})
    } else {
      js!(return undefined)
    }
  `
  expect(run(true)).toBe('Hello world')
  expect(run(false)).toBeUndefined()
})

test('surfaces thrown JavaScript errors', () => {
  const fail = (thrown: unknown) => rs`
    let thrown: JsValue = ${thrown};
    js!(throw @{thrown})
  `
  expect(() => fail(new Error('boom'))).toThrow('boom')
  expect(() => fail('thrown string')).toThrow('thrown string')
  expect(() => fail({ get message() { throw new Error('getter failed') } }))
    .toThrow('JavaScript snippet threw an exception')
})

test('preserves line-sensitive JavaScript and adjacent operator tokens', () => {
  expect(rs`js!(return
    3
  )`).toBeUndefined()
  expect(rs`js!(return @{3u32} === 3 && (null ?? 4) === 4)`).toBe(true)
})
