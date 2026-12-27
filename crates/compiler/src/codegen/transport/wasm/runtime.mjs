(() => {
  const NodeBuffer = __rustier_node_buffer;
  const values = [];
  let next = 0;
  let memory;
  let fixedView;
  let memoryBytes;
  let encoder;
  let pendingError;
  let pendingRecord;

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
    const buffer = memory.buffer;
    if (memoryBytes?.buffer !== buffer) memoryBytes = new Uint8Array(buffer);
    return __rustier_decode_text(memoryBytes, memoryIndex(ptr), memoryIndex(len));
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

  function __rustier_js_string_into(handle, ptr, len, failed) {
    try {
      const value = values[handle >>> 0];
      const buffer = memory.buffer;
      const offset = memoryIndex(ptr);
      if (typeof value === "string" && value.length <= 32 && value.length <= memoryIndex(len)) {
        if (memoryBytes?.buffer !== buffer) memoryBytes = new Uint8Array(buffer);
        if (__rustier_write_ascii(memoryBytes, offset, value) === value.length) return value.length;
      }
      const capacity = memoryIndex(len);
      if (value.length >= 512 && NodeBuffer && capacity >= value.length * 3) {
        return NodeBuffer.from(buffer, offset, capacity).write(value);
      }
      const bytes = new Uint8Array(buffer, offset, capacity);
      encoder ??= new TextEncoder();
      const { read, written } = encoder.encodeInto(value, bytes);
      if (read !== value.length || written > bytes.length) throw new RangeError("record too large");
      return written;
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_buffer_length(handle) {
    return values[handle >>> 0].length;
  }

  function __rustier_js_buffer_copy(handle, ptr, len) {
    const source = values[handle >>> 0];
    const offset = memoryIndex(ptr);
    const length = memoryIndex(len);
    const buffer = memory.buffer;
    if (length <= 64 && source.length === length) {
      if (memoryBytes?.buffer !== buffer) memoryBytes = new Uint8Array(buffer);
      for (let i = 0; i < length; i++) memoryBytes[offset + i] = source[i];
    } else {
      new Uint8Array(buffer, offset, length).set(source);
    }
    if (source === pendingRecord) {
      __rustier_large = new Uint8Array(source.buffer);
      pendingRecord = undefined;
    }
  }

  function __rustier_js_attach_buffer(kind, count, address, capacityBytes, align, failed) {
    try {
      return __rustier_js_insert(__rustier_attach_wasm_buffer(kind, Number(count), address, capacityBytes, align));
    } catch (error) {
      return valueResult(failed, error, 1);
    }
  }

  function __rustier_js_free_buffer(handle) {
    __rustier_free_buffer(values[handle >>> 0]);
  }

  function __rustier_js_read_buffer(handle, ptr) {
    const allocation = __rustier_get_buffer(values[handle >>> 0]);
    if (allocation === undefined) return -1;

    const offset = memoryIndex(ptr);
    const buffer = __rustier_current_buffer();
    if (fixedView?.buffer !== buffer) fixedView = new DataView(buffer);
    if (typeof ptr === "bigint") {
      fixedView.setBigUint64(offset, allocation.address, true);
      fixedView.setBigUint64(offset + 8, BigInt(allocation.bytes), true);
    } else {
      fixedView.setUint32(offset, allocation.address, true);
      fixedView.setUint32(offset + 4, allocation.bytes, true);
    }
    return allocation.kind;
  }

  function valueResult(failed, result, error) {
    const rooted = __rustier_js_insert(result);
    new DataView(memory.buffer).setUint32(memoryIndex(failed), error, true);
    return rooted;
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

  function result(ptr, value, type, fixed) {
    if (type === null) return 0;
    if (type === __rustier_scalar.JsValue) return __rustier_js_insert(value);
    if (!fixed) return __rustier_js_insert(__rustier_encode(type, value));
    const writer = {
      offset: memoryIndex(ptr),
      reserve() {
        if (!fixedView?.buffer.byteLength) fixedView = new DataView(memory.buffer);
        this.view = fixedView;
      },
    };
    type.write(writer, value);
    return 0;
  }

  return {
    valueResult,
    stringFromMemory,
    recordResult(ptr, capacity, type, value) {
      const bytes = __rustier_encode(type, value, (source, length) => {
        const limit = memoryIndex(capacity) - 1;
        if (length > limit || length > 255) return false;
        const offset = memoryIndex(ptr);
        const buffer = memory.buffer;
        if (memoryBytes?.buffer !== buffer) memoryBytes = new Uint8Array(buffer);
        for (let i = 0; i < length; i++) memoryBytes[offset + i] = source[i];
        memoryBytes[offset + limit] = length;
      });
      if (bytes === undefined) return 0;
      if (bytes.buffer.byteLength > 256 && bytes.buffer.byteLength <= __rustier_record_limit) {
        pendingRecord = bytes;
      }
      return __rustier_js_insert(bytes) + 1;
    },
    stringResult(ptr, capacity, value) {
      if (typeof value !== "string") throw new TypeError("expected String");
      if (value.length + 4 <= memoryIndex(capacity)) {
        const offset = memoryIndex(ptr);
        const buffer = memory.buffer;
        if (memoryBytes?.buffer !== buffer) memoryBytes = new Uint8Array(buffer);
        const end = __rustier_write_ascii(memoryBytes, offset + 4, value);
        if (end === value.length) {
          if (fixedView?.buffer !== buffer) fixedView = new DataView(buffer);
          fixedView.setUint32(offset, end, true);
          return 0;
        }
      }
      return __rustier_js_insert(value) + 1;
    },
    fail(ptr, error) {
      const slot = __rustier_js_insert(error);
      new DataView(memory.buffer).setUint32(memoryIndex(ptr), slot + 1, true);
    },
    result,
    get(index) { return values[index >>> 0]; },
    bindImport(fn, count, finish = __rustier_js_insert) {
      return (failed, ptr) => {
        try {
          if (count === 0) return finish(fn());
          if (count <= 3) {
            const buffer = memory.buffer;
            if (fixedView?.buffer !== buffer) fixedView = new DataView(buffer);
            const offset = memoryIndex(ptr);
            const a = values[fixedView.getUint32(offset, true)];
            if (count === 1) return finish(fn(a));
            const b = values[fixedView.getUint32(offset + 4, true)];
            if (count === 2) return finish(fn(a, b));
            return finish(fn(a, b, values[fixedView.getUint32(offset + 8, true)]));
          }
          const slots = new Uint32Array(memory.buffer, memoryIndex(ptr), count);
          return finish(fn(...Array.from(slots, slot => values[slot])));
        } catch (error) {
          return valueResult(failed, error, 1);
        }
      };
    },
    bindBytes(fn, inputs, output, fixed) {
      const pointer = __rustier_pointer_bytes === 4
        ? function () { return __rustier_scalar.u32.read(this); }
        : function () {
            const start = this.offset;
            this.offset += 8;
            return this.view.getBigUint64(start, true);
          };
      return (failed, dst, ptr, len) => {
        try {
          const buffer = memory.buffer;
          if (fixedView?.buffer !== buffer) fixedView = new DataView(buffer);
          const reader = { memory, offset: memoryIndex(ptr), string: stringFromMemory, view: fixedView, pointer };
          const value = inputs.length === 1
            ? fn(inputs[0].read(reader))
            : fn(...inputs.map(type => type.read(reader)));
          return result(dst, value, output, fixed);
        } catch (error) {
          return valueResult(failed, error, 1);
        }
      };
    },
    __rustier_js_panic(ptr, len) {
      pendingError = new Error(`Rust ${stringFromMemory(ptr, len)}`);
      pendingError.name = "RustPanic";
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
    __rustier_js_type_of,
    __rustier_js_number,
    __rustier_js_boolean,
    __rustier_js_string_encode,
    __rustier_js_string_into,
    __rustier_js_buffer_length,
    __rustier_js_buffer_copy,
    __rustier_js_attach_buffer,
    __rustier_js_free_buffer,
    __rustier_js_read_buffer,
    __rustier_js_exception_message,
    __rustier_js_clone_ref,
    __rustier_js_take,
    __rustier_js_drop_ref,
  };
})()
