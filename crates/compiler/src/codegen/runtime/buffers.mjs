const __rustier_buffer_types_by_kind = [...__rustier_buffer_types.values()];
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
