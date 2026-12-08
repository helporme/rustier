const __rustier_array_types = new Map([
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
const __rustier_get_array_type = __rustier_array_types.get.bind(__rustier_array_types);
const __rustier_array_allocations = new Map();
const __rustier_get_typed_array = __rustier_array_allocations.get.bind(__rustier_array_allocations);
const __rustier_register_typed_array = __rustier_array_allocations.set.bind(__rustier_array_allocations);
const __rustier_unregister_typed_array = __rustier_array_allocations.delete.bind(__rustier_array_allocations);

export function alloc(kind, count) {
  const type = __rustier_get_array_type(kind);
  if (type === undefined) throw new TypeError("Invalid Rustier typed array kind");
  if (!Number.isSafeInteger(count) || count < 0) throw new RangeError("Invalid typed array element count");

  const allocation = __rustier_alloc_typed_array(type, count);
  __rustier_register_typed_array(allocation.array, allocation);
  return allocation.array;
}

export function free(array) {
  const allocation = __rustier_get_typed_array(array);
  if (allocation === undefined) return;

  __rustier_unregister_typed_array(array);
  __rustier_free_typed_array(allocation);
}
