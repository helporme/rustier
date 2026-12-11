(() => {
  const missingOwnField = Symbol();
  const values = [];
  let next = 0;
  let memory;
  let encoder;
  let decoder;
  let pendingError;

  function __rustier_js_set_error(ptr, len) {
    pendingError = new Error(stringFromMemory(ptr, len));
    pendingError.name = "RustError";
  }

  function __rustier_js_check_error() {
    if (pendingError !== undefined) {
      const error = pendingError;
      pendingError = undefined;
      throw error;
    }
  }

  function __rustier_js_init_memory(value) {
    memory = value;
  }

  function memoryIndex(value) {
    return typeof value === "bigint" ? Number(value) : value >>> 0;
  }

  function __rustier_js_insert(value) {
    if (next === values.length) {
      values.push(next + 1);
    }
    const index = next;
    next = values[index];
    values[index] = value;
    return index;
  }

  function __rustier_js_new_number(value) {
    return __rustier_js_insert(value);
  }

  function __rustier_js_new_u64(value) {
    return __rustier_js_insert(BigInt.asUintN(64, value));
  }

  function __rustier_js_i64(handle, invalid) {
    const value = values[handle >>> 0];
    if (typeof value === "bigint" && BigInt.asIntN(64, value) === value) return value;
    new DataView(memory.buffer).setUint8(memoryIndex(invalid), 1);
    return 0n;
  }

  function __rustier_js_u64(handle, invalid) {
    const value = values[handle >>> 0];
    if (typeof value === "bigint" && BigInt.asUintN(64, value) === value) return value;
    new DataView(memory.buffer).setUint8(memoryIndex(invalid), 1);
    return 0n;
  }

  function __rustier_js_new_i128(low, high) {
    return __rustier_js_insert((high << 64n) | BigInt.asUintN(64, low));
  }

  function __rustier_js_new_u128(low, high) {
    return __rustier_js_insert((BigInt.asUintN(64, high) << 64n) | BigInt.asUintN(64, low));
  }

  function __rustier_js_bigint_two_words(handle, ptr) {
    const value = values[handle >>> 0];
    if (typeof value !== "bigint") return -1;
    const negative = value < 0n;
    const magnitude = negative ? -value : value;
    if (magnitude >= (1n << 128n)) return -1;
    const offset = memoryIndex(ptr);
    const view = new DataView(memory.buffer);
    view.setBigUint64(offset, magnitude, true);
    view.setBigUint64(offset + 8, magnitude >> 64n, true);
    return negative ? 1 : 0;
  }

  function stringFromMemory(ptr, len) {
    decoder ??= new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    const bytes = new Uint8Array(memory.buffer, memoryIndex(ptr), memoryIndex(len));
    return decoder.decode(bytes);
  }

  function __rustier_js_new_string(ptr, len) {
    return __rustier_js_insert(stringFromMemory(ptr, len));
  }

  function __rustier_js_new_boolean(value) {
    return __rustier_js_insert(value !== 0);
  }

  function __rustier_js_new_symbol(ptr, len, hasDescription) {
    return __rustier_js_insert(Symbol(hasDescription ? stringFromMemory(ptr, len) : undefined));
  }

  function __rustier_js_null() {
    return __rustier_js_insert(null);
  }

  function __rustier_js_undefined() {
    return __rustier_js_insert(undefined);
  }

  function __rustier_js_new_object() {
    return __rustier_js_insert({});
  }

  function __rustier_js_own_field(handle, ptr, len, failed) {
    try {
      const object = values[handle >>> 0];
      const value = __rustier_get_owned_field(object, stringFromMemory(ptr, len), missingOwnField);
      return value === missingOwnField ? -1 : __rustier_js_insert(value);
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_define_field(handle, ptr, len, value, failed) {
    try {
      Object.defineProperty(values[handle >>> 0], stringFromMemory(ptr, len), {
        __proto__: null, value: values[value >>> 0], writable: true, enumerable: true, configurable: true
      });
      return 0;
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_set_array_index(handle, index, value, failed) {
    try {
      values[handle >>> 0][index >>> 0] = values[value >>> 0];
      return 0;
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_type_of(handle) {
    const value = values[handle >>> 0];
    if (value === null)
      return 6;
    switch (typeof value) {
      case "string":
        return 0;
      case "number":
        return 1;
      case "bigint":
        return 2;
      case "boolean":
        return 3;
      case "symbol":
        return 4;
      case "undefined":
        return 5;
      case "object":
        return 7;
      case "function":
        return 8;
    }
  }

  function __rustier_js_number(handle) {
    return values[handle >>> 0];
  }

  function __rustier_js_boolean(handle) {
    return values[handle >>> 0];
  }

  function __rustier_js_string_encode(handle) {
    encoder ??= new TextEncoder();
    return __rustier_js_insert(encoder.encode(values[handle >>> 0]));
  }

  function __rustier_js_buffer_length(handle) {
    return values[handle >>> 0].length;
  }

  function __rustier_js_buffer_copy(handle, ptr, len) {
    const bytes = new Uint8Array(memory.buffer, memoryIndex(ptr), memoryIndex(len));
    bytes.set(values[handle >>> 0]);
  }

  function __rustier_js_attach_typed_array(kind, count, address, failed) {
    try {
      return __rustier_js_insert(__rustier_attach_wasm_typed_array(kind, count, address));
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_unregister_typed_array(handle) {
    return __rustier_unregister_typed_array(values[handle >>> 0]);
  }

  function __rustier_js_read_typed_array(handle, ptr) {
    const allocation = __rustier_get_typed_array(values[handle >>> 0]);
    if (allocation === undefined) return false;

    const offset = memoryIndex(ptr);
    const view = new DataView(memory.buffer);
    view.setBigUint64(offset, BigInt(allocation.offset), true);
    view.setBigUint64(offset + 8, BigInt(allocation.bytes), true);
    view.setBigUint64(offset + 16, BigInt(allocation.kind), true);
    return true;
  }

  function valueResult(failed, result, error) {
    const rooted = __rustier_js_insert(result);
    new DataView(memory.buffer).setUint32(memoryIndex(failed), error, true);
    return rooted;
  }

  function argumentsFromMemory(ptr, len) {
    const length = memoryIndex(len);
    const handles = new Uint32Array(memory.buffer, memoryIndex(ptr), length);
    const args = new Array(length);
    for (let index = 0; index < length; index++) {
      args[index] = values[handles[index]];
    }
    return args;
  }

  function __rustier_js_exception_message(handle) {
    try {
      return __rustier_js_insert(Reflect.get(values[handle >>> 0], "message"));
    } catch {
      return __rustier_js_insert(undefined);
    }
  }

  function __rustier_js_clone_ref(handle) {
    return __rustier_js_insert(values[handle >>> 0]);
  }

  function __rustier_js_take(handle) {
    const value = values[handle >>> 0];
    __rustier_js_drop_ref(handle);
    return value;
  }

  function __rustier_js_drop_ref(handle) {
    handle >>>= 0;
    values[handle] = next;
    next = handle;
  }

  return {
    bindImport(fn) {
      return (ptr, len, failed) => {
        try {
          return valueResult(failed, fn(...argumentsFromMemory(ptr, len)), 0);
        } catch (error) {
          return valueResult(failed, error, 1);
        }
      };
    },
    __rustier_js_set_error,
    __rustier_js_check_error,
    __rustier_js_init_memory,
    __rustier_js_insert,
    __rustier_js_new_number,
    __rustier_js_new_i64: __rustier_js_insert,
    __rustier_js_new_u64,
    __rustier_js_i64,
    __rustier_js_u64,
    __rustier_js_new_i128,
    __rustier_js_new_u128,
    __rustier_js_bigint_two_words,
    __rustier_js_new_string,
    __rustier_js_new_boolean,
    __rustier_js_new_symbol,
    __rustier_js_null,
    __rustier_js_undefined,
    __rustier_js_new_object,
    __rustier_js_own_field,
    __rustier_js_define_field,
    __rustier_js_set_array_index,
    __rustier_js_type_of,
    __rustier_js_number,
    __rustier_js_boolean,
    __rustier_js_string_encode,
    __rustier_js_buffer_length,
    __rustier_js_buffer_copy,
    __rustier_js_attach_typed_array,
    __rustier_js_unregister_typed_array,
    __rustier_js_read_typed_array,
    __rustier_js_exception_message,
    __rustier_js_clone_ref,
    __rustier_js_take,
    __rustier_js_drop_ref,
  };
})()
