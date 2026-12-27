import { expect, test } from 'vitest'
import { rs } from 'rustier'
import { rustierDiags } from '$build/diags'

const diagnostics = rustierDiags.filter(message => message.includes('/handle-lifetimes-throws.test.ts:'))

function expectLifetimeError(snippet: string, invalid: () => unknown) {
  const error = diagnostics.find(message => message.includes(snippet))
  expect(error).toMatch(/^E0277/)
  expect(error).toContain('does not implement `Js`')
  expect(invalid).toThrow(error)
}

test('ADTs with static lifetime arguments report diagnostics and throw', () => {
  expectLifetimeError('rs`handy_crate::Borrowed("Hello")`', () => rs`handy_crate::Borrowed("Hello")`)
})

test('lifetimes hidden behind aliases report diagnostics and throw', () => {
  expectLifetimeError('type StaticBorrow', () => rs`type StaticBorrow = handy_crate::Borrowed<'static>; StaticBorrow { 0: "Hello" }`)
})

test('nested lifetime arguments report diagnostics and throw', () => {
  expectLifetimeError('rs`Some(handy_crate::Borrowed', () => rs`Some(handy_crate::Borrowed("Hello"))`)
})
