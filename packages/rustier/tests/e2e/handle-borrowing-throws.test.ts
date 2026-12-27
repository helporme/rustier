import { expect, test } from 'vitest'
import { rs } from 'rustier'
import { rustierDiags } from '$build/diags'

const diagnostics = rustierDiags.filter(message => message.includes('/handle-borrowing-throws.test.ts:'))

function expectReferenceError(snippet: string, invalid: () => unknown) {
  const error = diagnostics.find(message => message.includes(snippet))
  expect(error).toMatch(/^E0308/)
  expect(error).toContain('JsValue')
  expect(invalid).toThrow(error)
}

test('shared references report diagnostics and throw', () => {
  expectReferenceError('let value: &u32 = &42; value', () => rs`let value: &u32 = &42; value`)
})

test('mutable references report diagnostics and throw', () => {
  expectReferenceError('let value: &mut u32 = Box::leak', () => rs`let value: &mut u32 = Box::leak(Box::new(42)); value`)
})

test('string slices report diagnostics and throw', () => {
  expectReferenceError('rs`"Hello"`', () => rs`"Hello"`)
})

test('shared handle references report diagnostics and throw', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`
  expectReferenceError('let shared: &handy_crate::Message', () => rs`let shared: &handy_crate::Message = ${message}; shared`)
})

test('mutable handle references report diagnostics and throw', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`
  expectReferenceError('let mutable: &mut handy_crate::Message', () => rs`let mutable: &mut handy_crate::Message = ${message}; mutable`)
})

test('nested references report diagnostics and throw', () => {
  const invalid = () => rs`vec!["Hello"]`
  const error = diagnostics.find(message => message.includes('rs`vec!["Hello"]`'))

  expect(error).toMatch(/^E0277/)
  expect(error).toContain('does not implement `Js`')
  expect(invalid).toThrow(error)
})

test('multiple shared borrows work and conflicting borrows throw without deadlocking', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`

  expect(rs`
    let first: &handy_crate::Message = ${message};
    let second: &handy_crate::Message = ${message};
    first.0 == second.0
  `).toBe(true)
  expect(() => rs`
    let first: &handy_crate::Message = ${message};
    let second: &mut handy_crate::Message = ${message};
    second.0 = first.0;
  `).toThrow(/borrow/i)
  expect(rs`let value: &handy_crate::Message = ${message}; value.0.to_owned()`).toBe('Hello')
})

test('reentrant calls cannot move a borrowed value and release locks after returning', () => {
  const message = rs`handy_crate::Message("Hello").into_handle()`
  const take = () => rs`let value: handy_crate::Message = take(${message})?; value.0.to_owned()`
  let calls = 0
  const callback = () => {
    calls++
    expect(take).toThrow(/borrow/i)
  }

  rs`
    let message: &handy_crate::Message = ${message};
    let callback: JsValue = ${callback};
    js!(@{callback}()).unwrap();
    assert_eq!(message.0, "Hello");
  `
  expect(calls).toBe(1)
  expect(take()).toBe('Hello')
})
