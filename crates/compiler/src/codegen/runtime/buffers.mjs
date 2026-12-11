const __rustier_buffer_types = new Map([
  ["i8",  { constructor: Int8Array, size: 1, kind: 0 }],
  ["u8",  { constructor: Uint8Array, size: 1, kind: 1 }],
  ["i16", { constructor: Int16Array, size: 2, kind: 2 }],
  ["u16", { constructor: Uint16Array, size: 2, kind: 3 }],
  ["i32", { constructor: Int32Array, size: 4, kind: 4 }],
  ["u32", { constructor: Uint32Array, size: 4, kind: 5 }],
  ["i64", { constructor: BigInt64Array, size: 8, kind: 6 }],
  ["u64", { constructor: BigUint64Array, size: 8, kind: 7 }],
  ["f32", { constructor: Float32Array, size: 4, kind: 8 }],
  ["f64", { constructor: Float64Array, size: 8, kind: 9 }],
]);
const __rustier_get_buffer_type = __rustier_buffer_types.get.bind(__rustier_buffer_types);

export function buffer(kind, count) {
  const type = __rustier_get_buffer_type(kind);
  if (type === undefined) throw new TypeError("Invalid Rustier buffer kind");
  if (!Number.isSafeInteger(count) || count < 0) throw new RangeError("Invalid buffer element count");

  return __rustier_alloc_buffer(type, count);
}

export function free(buffer) {
  __rustier_free_buffer(buffer);
}
