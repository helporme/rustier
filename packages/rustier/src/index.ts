export const env = Symbol('rustier.env')

type TypedArrayViews = {
  i8: Int8Array<ArrayBuffer>
  u8: Uint8Array<ArrayBuffer>
  i16: Int16Array<ArrayBuffer>
  u16: Uint16Array<ArrayBuffer>
  i32: Int32Array<ArrayBuffer>
  u32: Uint32Array<ArrayBuffer>
  i64: BigInt64Array<ArrayBuffer>
  u64: BigUint64Array<ArrayBuffer>
  f32: Float32Array<ArrayBuffer>
  f64: Float64Array<ArrayBuffer>
}

export type TypedArrayKind = keyof TypedArrayViews

declare const typedArrayKind: unique symbol

export type TypedArray<K extends TypedArrayKind = TypedArrayKind> = TypedArrayViews[K] & {
  readonly [typedArrayKind]: K
}

export function alloc<K extends TypedArrayKind>(
  _kind: K,
  _elementCount: number,
): TypedArray<K> {
  throw new Error('alloc calls must be compiled by the Rustier plugin')
}

/** Releases the allocation. Do not use the buffer or any view of it afterward. */
export function free(_buffer: TypedArray): void {
  throw new Error('free calls must be compiled by the Rustier plugin')
}

export function rs(
  _strings: TemplateStringsArray,
  ..._values: unknown[]
): any {
  throw new Error('rs templates must be compiled by the Rustier plugin')
}
