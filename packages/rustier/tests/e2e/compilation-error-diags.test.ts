import { expect, test } from 'vitest'
import { rs } from 'rustier'
import { rustierDiags } from '$build/diags'

const diagnostics = rustierDiags.filter(message => message.includes('/compilation-error-diags.test.ts:'))

test('owned types without Js need an explicit handle on either side of rs', () => {
  const invalidOutput = () => rs`struct Local(u32); Local(42)`
  const invalidInput = (input: unknown) => rs`let data: handy_crate::Message = ${input}; data.0.to_owned()`
  const output = diagnostics.find(message => message.includes('`Local` does not implement `Js`'))
  const input = diagnostics.find(message => message.includes('`Message` does not implement `Js`'))

  expect(output).toMatch(/^E0277/)
  expect(output).toContain('.into_handle()')
  expect(input).toMatch(/^E0277/)
  expect(input).toContain('take(handle)?')
  expect(invalidOutput).toThrow(output)
  expect(() => invalidInput({})).toThrow(input)
})

test('invalid let statements report diagnostics and throw', () => {
  const invalid = () => rs`let = ;`
  const error = diagnostics.find(message => message.includes('rs`let = ;`'))

  expect(error).toMatch(/^syntax-error/)
  expect(invalid).toThrow(error)
})

test('incomplete function declarations report diagnostics and throw', () => {
  const invalid = () => rs`fn broken( {`
  const error = diagnostics.find(message => message.includes('rs`fn broken( {`'))

  expect(error).toMatch(/^syntax-error/)
  expect(invalid).toThrow(error)
})

test('invalid expressions report diagnostics with source code and throw', () => {
  const invalid = () => rs`{x} + 3`
  const error = diagnostics.find(message => message.includes('rs`{x} + 3`'))

  expect(error).toMatch(/^syntax-error/)
  expect(error).toContain('expected expression, item or let statement')
  expect(invalid).toThrow(error)
})
