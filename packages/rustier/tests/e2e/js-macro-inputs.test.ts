import { expect, test } from 'vitest'
import { env, rs } from 'rustier'

const placements = [
  {
    name: 'inline rs',
    inputAt: (object: object, index: number) => rs`
      let object: JsValue = ${object};
      let index: u8 = ${index};
      js!(return [
        @{i8::MIN}, @{i16::MIN}, @{i32::MIN}, @{u8::MAX}, @{u16::MAX}, @{u32::MAX},
        @{1.25f32}, @{-2.5f64}, @{String::from("héllo")}, @{true}, @{()}, @{object}, @{Rs::new(handy_crate::CopyValue(73))}
      ][@{index}])
    `,
  },
  {
    name: 'handy-crate',
    inputAt: (object: object, index: number) => rs`handy_crate::js_input_at(${env}, ${object}, ${index})`,
  },
]

for (const placement of placements) {
  test(`${placement.name}: returns primitive inputs, JS values and Rust handles`, () => {
    const object = {}
    const primitives = [
      -128, -32768, -2147483648, 255, 65535, 4294967295,
      1.25, -2.5, 'héllo', true, undefined,
    ]
    primitives.forEach((expected, index) => expect(placement.inputAt(object, index)).toBe(expected))
    expect(placement.inputAt(object, 11)).toBe(object)
    const handle = placement.inputAt(object, 12)
    expect(rs`let item: handy_crate::CopyValue = take(${handle})?; item.0`).toBe(73)
  })
}

test('preserves JS identity and wraps an opaque Rust input as an Rs handle', () => {
  const object = {}
  const pair = rs`
    let object: JsValue = ${object};
    js!(
      const item = @{Rs::new(handy_crate::CopyValue(13))};
      return { object: @{object}, item };
    )
  `
  expect(pair.object).toBe(object)
  expect(rs`let item: handy_crate::CopyValue = take(${pair.item})?; item.0`).toBe(13)
})

test('moves JS handles, preserves identity through clones and accepts borrowed strings', () => {
  expect(rs`
    let object = js!({})?;
    let text = String::from("hello");
    js!(@{object.clone()}.text = @{text.as_str()})?;
    js!(bool; return @{object}.text === "hello" && Array.isArray(@{vec![1, 2]}))
  `).toBe(true)
})

test('uses derived conversions in both directions', () => {
  expect(rs`
    use handy_crate::conversions::Item;
    let item = js!(Item; return @{Item::Named { count: 7 }})?;
    Ok(matches!(item, Item::Named { count: 7 }))
  `).toBe(true)
})

test('evaluates interpolations once in order and supports reentrant calls', () => {
  const callback = () => rs`js!(return 3)`
  expect(rs`
    let callback: rustier::JsValue = ${callback};
    let mut n = 0;
    js!(return [@{{ n += 1; n }}, @{callback}(), @{{ n += 1; n }}])
  `).toEqual([1, 3, 2])
})

test('one JavaScript body accepts distinct layouts, including generic calls', () => {
  expect(rs`js!(return @{0xffffffffu32})`).toBe(0xffffffff)
  expect(rs`js!(return @{-1i32})`).toBe(-1)
  expect(rs`js!(return @{-0.0f64})`).toBe(-0)
  expect(rs`js!(return @{true})`).toBe(true)
  expect(rs`js!(return @{()})`).toBeUndefined()
  expect(rs`handy_crate::deferred(42.5f32).at(${env})`).toBe(42.5)
  expect(rs`handy_crate::deferred("hi 🌱".to_owned()).at(${env})`).toBe('hi 🌱')
})

test('mixed scalar widths, unsigned values and zero-width arguments preserve their positions', () => {
  const obj = {}
  const result = rs`
    let obj: JsValue = ${obj};
    js!(return [
      @{255u8}, @{-1i8}, @{u16::MAX}, @{i16::MIN}, @{u32::MAX}, @{i32::MIN},
      @{-0.0f32}, @{f64::INFINITY}, @{true}, @{()}, @{obj}, @{false}
    ])
  `
  expect(result).toStrictEqual([255, -1, 65535, -32768, 0xffffffff, -2147483648, -0, Infinity, true, undefined, obj, false])
  expect(result[10]).toBe(obj)
})

test('calls with more than 16 arguments retain every layout and value', () => {
  expect(rs`js!(return [
    @{()}, @{1u8}, @{2u16}, @{3u32}, @{4i8}, @{5i16}, @{6i32}, @{7.0f32},
    @{8.0f64}, @{true}, @{"ten"}, @{11u32}, @{12u32}, @{13u32}, @{14u32},
    @{15u32}, @{-16i32}, @{false}
  ])`).toStrictEqual([undefined, 1, 2, 3, 4, 5, 6, 7, 8, true, 'ten', 11, 12, 13, 14, 15, -16, false])
})

