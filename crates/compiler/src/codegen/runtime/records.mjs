
function __rustier_record_callback(fn, inputs, output) {
  if (!inputs) return (...args) => __rustier_encode(output, fn(...args), __rustier_local_result);
  let spare;
  return function (bytes) {
    let reader;
    if (typeof bytes === "number") {
      reader = spare;
      spare = undefined;
      if (!reader) {
        const buffer = new ArrayBuffer(32);
        reader = { view: new DataView(buffer), bytes: new Uint8Array(buffer), offset: 0 };
      }
      reader.offset = 0;
      for (let i = 0; i < arguments.length; i++) reader.view.setUint32(i * 4, arguments[i], true);
    } else {
      reader = { view: new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), bytes, offset: 0 };
    }
    let value;
    try {
      value = inputs.length === 1
        ? fn(inputs[0].read(reader))
        : fn(...inputs.map(type => type.read(reader)));
    } finally {
      if (typeof bytes === "number") spare = reader;
    }
    return output ? __rustier_encode(output, value) : value;
  };
}

let __rustier_local_view;
const __rustier_record_chunk = 65536;
const __rustier_record_limit = __rustier_record_chunk + 4;
let __rustier_large;

function __rustier_local_result(bytes, length) {
  if (bytes.length > __rustier_record_limit) return false;
  if (__rustier_local_view?.buffer !== bytes.buffer || __rustier_local_view.length !== length) {
    __rustier_local_view = bytes.subarray(0, length);
  }
  if (bytes.length > 256) __rustier_large = bytes;
  return __rustier_local_view;
}

const __rustier_has_own = Function.call.bind(Object.prototype.hasOwnProperty);

function __rustier_own(object, key, optional) {
  const d = Object.getOwnPropertyDescriptor(object, key);
  if (!d && optional) return undefined;
  if (!d) throw new TypeError(`missing required field \`${key}\``);
  return __rustier_has_own(d, "value") ? d.value
    : d.get === undefined ? undefined : Reflect.apply(d.get, object, []);
}

function __rustier_recursive(build) {
  const self = Object.create(null);
  return Object.assign(self, build(self));
}

function __rustier_optional(item) {
  return {
    read(reader) {
      return __rustier_scalar.bool.read(reader) ? item.read(reader) : undefined;
    },
    write(writer, value) {
      const present = value !== undefined && value !== null;
      __rustier_scalar.bool.write(writer, present);
      if (present) item.write(writer, value);
    },
  };
}

function __rustier_length(value) {
  if (!Array.isArray(value)) throw new TypeError("expected an array");
  return value.length;
}

function __rustier_checked_length(value) {
  const n = __rustier_length(value);
  if (typeof n !== "number" || (n >>> 0) !== n) throw new TypeError("expected an array");
  return n;
}

function __rustier_array_length(value, length, size = __rustier_length) {
  const actual = size(value);
  if (actual !== length) throw new TypeError(`expected array length ${length}, got ${actual}`);
}

function __rustier_read_array(reader, length, item, fields) {
  if (item) {
    switch (length) {
      case 0: return [];
      case 1: return [item.read(reader)];
      case 2: return [item.read(reader), item.read(reader)];
      case 3: return [item.read(reader), item.read(reader), item.read(reader)];
      case 4: return [item.read(reader), item.read(reader), item.read(reader), item.read(reader)];
    }
  }
  const out = Object.setPrototypeOf(new Array(length), null);
  for (let i = 0; i < length; i++) out[i] = (item ?? fields[i]).read(reader);
  return Object.setPrototypeOf(out, Array.prototype);
}

function __rustier_fixed(length, item, fields, size) {
  const bulk = length > 4 && item && Object.hasOwn(item, "readArray");
  return {
    read(reader) {
      if (bulk) return item.readArray(reader, length);
      return __rustier_read_array(reader, length, item, fields);
    },
    write(writer, value) {
      __rustier_array_length(value, length, size);
      for (let i = 0; i < length; i++) (item ?? fields[i]).write(writer, value[i]);
    },
  };
}

function __rustier_list(item, size = __rustier_length) {
  return {
    read(reader) {
      if (reader.memory) {
        const kind = __rustier_scalar.u8.read(reader);
        if (kind) {
          const type = __rustier_buffer_types_by_kind[kind - 1];
          const ptr = Number(reader.pointer());
          const len = __rustier_scalar.u32.read(reader);
          return type.toArray(new type.constructor(reader.memory.buffer, ptr, len));
        }
      }
      const length = __rustier_scalar.u32.read(reader);
      return __rustier_read_array(reader, length, item);
    },
    write(writer, value) {
      const length = size(value);
      __rustier_scalar.u32.write(writer, length);
      for (let i = 0; i < length; i++) item.write(writer, value[i]);
    },
  };
}

function __rustier_record_list(stride, read, write) {
  const chunk = Math.floor(__rustier_record_chunk / stride);
  const item = {
    read(reader) {
      const offset = reader.offset;
      reader.offset += stride;
      return read(reader.view, offset);
    },
  };
  return {
    read(reader) {
      const { view } = reader;
      const header = reader.offset + (reader.memory ? 1 : 0);
      const length = view.getUint32(header, true);
      let offset = header + 4;
      if (length <= 4) {
        reader.offset = offset;
        return __rustier_read_array(reader, length, item);
      }
      const out = Object.setPrototypeOf(new Array(length), null);
      for (let i = 0; i < length; i++, offset += stride) out[i] = read(view, offset);
      reader.offset = offset;
      return Object.setPrototypeOf(out, Array.prototype);
    },
    write(writer, value) {
      const length = __rustier_scalar.u32.convert(__rustier_length(value));
      writer.reserve(4 + Math.min(length, chunk) * stride);
      writer.view.setUint32(writer.offset, length, true);
      writer.offset += 4;
      for (let i = 0; i < length;) {
        const end = Math.min(length, i + chunk);
        if (i) writer.reserve((end - i) * stride);
        const view = writer.view;
        let offset = writer.offset;
        for (; i < end; i++, offset += stride) write(view, offset, value[i]);
        writer.offset = offset;
      }
    },
  };
}

function __rustier_set(item) {
  return {
    read(reader) {
      const length = __rustier_scalar.u32.read(reader);
      const result = new Set();
      for (let i = 0; i < length; i++) result.add(item.read(reader));
      return result;
    },
    write(writer, value) {
      const start = writer.offset;
      __rustier_scalar.u32.write(writer, 0);
      let length = 0;
      for (const element of Set.prototype.values.call(value)) {
        item.write(writer, element);
        length++;
      }
      writer.view.setUint32(start, length, true);
    },
  };
}

function __rustier_map(key, item) {
  const record = key === __rustier_scalar.String || key === __rustier_scalar.char;
  return {
    read(reader) {
      const length = __rustier_scalar.u32.read(reader);
      const result = record ? {} : new Map();
      for (let i = 0; i < length; i++) {
        const k = key.read(reader);
        const v = item.read(reader);
        if (record) {
          Object.defineProperty(result, k, {
            __proto__: null, value: v, writable: true, enumerable: true, configurable: true,
          });
        } else {
          result.set(k, v);
        }
      }
      return result;
    },
    write(writer, value) {
      if (record) {
        if (value === null || typeof value !== "object") throw new TypeError("expected a record");
        const proto = Object.getPrototypeOf(value);
        if (proto !== null && Object.getPrototypeOf(proto) !== null) throw new TypeError("expected a record");
      }
      const entries = record ? Object.entries(value) : Map.prototype.entries.call(value);
      const start = writer.offset;
      __rustier_scalar.u32.write(writer, 0);
      let length = 0;
      for (const [k, v] of entries) {
        key.write(writer, k);
        item.write(writer, v);
        length++;
      }
      writer.view.setUint32(start, length, true);
    },
  };
}

const __rustier_unknown_variant = Symbol();

function __rustier_unit_enum(owner, names) {
  const indices = new Map(names.map((name, i) => [name, i]));
  return {
    convert(value) {
      if (typeof value !== "string") throw new TypeError("expected String");
      const index = indices.get(value);
      if (index !== undefined) return index;
      const normalized = value.replace(/[\ud800-\udfff]/gu, "\ufffd");
      if (indices.has(normalized)) return indices.get(normalized);
      throw new TypeError(`unknown ${owner} variant \`${normalized}\``);
    },
    read(reader) { return names[__rustier_scalar.u32.read(reader)]; },
    write(writer, value) { __rustier_scalar.u32.write(writer, this.convert(value)); },
  };
}

function __rustier_tagged(tag, variants, unknown) {
  const index = variants.length <= 255 ? __rustier_scalar.u8
    : variants.length <= 65535 ? __rustier_scalar.u16 : __rustier_scalar.u32;
  const indices = new Map(variants.map(([name], i) => [name, i]));
  return {
    read(reader) {
      const [name, fields] = variants[index.read(reader)];
      if (Object.hasOwn(fields, "readTagged")) return fields.readTagged(reader, name);
      const payload = fields.read(reader);
      if (Object.hasOwn(fields, "positional")) return { values: payload, [tag]: name };
      Object.defineProperty(payload, tag, {
        __proto__: null, value: name, writable: true, enumerable: true, configurable: true,
      });
      return payload;
    },
    write(writer, value) {
      let name = __rustier_own(value, tag);
      if (unknown !== undefined) {
        if (typeof name !== "string") throw new TypeError("expected String");
        name = name.replace(/[\ud800-\udfff]/gu, "\ufffd");
      }
      const i = indices.get(name);
      if (i === undefined) {
        index.write(writer, variants.length);
        __rustier_scalar.String.write(writer, name);
        if (unknown !== undefined) throw unknown;
        return;
      }
      index.write(writer, i);
      const fields = variants[i][1];
      fields.write(writer, Object.hasOwn(fields, "positional") ? __rustier_own(value, "values") : value);
    },
  };
}

function __rustier_number(name, kind, size, valid) {
  const get = DataView.prototype["get" + kind];
  const set = DataView.prototype["set" + kind];
  function convert(x) {
    if (typeof x !== "number" || !valid(x)) throw new TypeError(`expected ${name}`);
    return x;
  }
  return {
    convert,
    read(reader) {
      const offset = reader.offset;
      reader.offset += size;
      return get.call(reader.view, offset, true);
    },
    readArray(reader, length) {
      const { view, offset } = reader;
      const out = Object.setPrototypeOf(new Array(length), null);
      for (let i = 0; i < length; i++) out[i] = get.call(view, offset + i * size, true);
      reader.offset = offset + length * size;
      return Object.setPrototypeOf(out, Array.prototype);
    },
    write(writer, x) {
      convert(x);
      writer.reserve(size);
      set.call(writer.view, writer.offset, x, true);
      writer.offset += size;
    },
  };
}

const __rustier_as_u64 = BigInt.asUintN;
const __rustier_as_i64 = BigInt.asIntN;

function __rustier_bigint(name, size, narrow) {
  const fits = size !== 8 ? x => narrow(8 * size, x) === x
    : narrow === __rustier_as_u64 ? x => __rustier_as_u64(64, x) === x
    : x => __rustier_as_i64(64, x) === x;
  function convert(x) {
    if (typeof x !== "bigint" || !fits(x)) throw new TypeError(`expected ${name}`);
    return x;
  }
  return {
    convert,
    read(reader) {
      const { view, offset } = reader;
      reader.offset += size;
      if (size === 4) return narrow(32, BigInt(view.getUint32(offset, true)));
      const low = view.getBigUint64(offset, true);
      if (size === 8) return narrow(64, low);
      return narrow(128, low | (view.getBigUint64(offset + 8, true) << 64n));
    },
    write(writer, x) {
      convert(x);
      writer.reserve(size);
      const { view, offset } = writer;
      writer.offset += size;
      if (size === 4) view.setUint32(offset, Number(x), true);
      else view.setBigUint64(offset, x, true);
      if (size === 16) view.setBigUint64(offset + 8, x >> 64n, true);
    },
  };
}

let __rustier_text_encoder;
let __rustier_text_decoder;

function __rustier_decode_text(bytes, start, length) {
  const end = start + length;
  if (length <= 32) {
    let text = "";
    let i = start;
    for (; i < end && bytes[i] < 128; i++) text += String.fromCharCode(bytes[i]);
    if (i === end) return text;
  }
  __rustier_text_decoder ??= new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  const input = bytes.buffer.resizable ? bytes.slice(start, end) : bytes.subarray(start, end);
  return __rustier_text_decoder.decode(input);
}

function __rustier_write_ascii(bytes, offset, value) {
  let i = 0;
  for (; i < value.length; i++) {
    const code = value.charCodeAt(i);
    if (code > 127) break;
    bytes[offset + i] = code;
  }
  return i;
}

const __rustier_scalar = {
  usize: __rustier_bigint("usize", __rustier_pointer_bytes, BigInt.asUintN),
  isize: __rustier_bigint("isize", __rustier_pointer_bytes, BigInt.asIntN),
  u64: __rustier_bigint("u64", 8, BigInt.asUintN),
  i64: __rustier_bigint("i64", 8, BigInt.asIntN),
  u128: __rustier_bigint("u128", 16, BigInt.asUintN),
  i128: __rustier_bigint("i128", 16, BigInt.asIntN),
  char: {
    read(reader) { return String.fromCodePoint(__rustier_scalar.u32.read(reader)); },
    write(writer, value) {
      if (typeof value !== "string" || !value.length) throw new TypeError("expected char");
      const code = value.codePointAt(0);
      if (value.length !== (code > 65535 ? 2 : 1)) throw new TypeError("expected char");
      __rustier_scalar.u32.write(writer, code >= 0xd800 && code <= 0xdfff ? 0xfffd : code);
    },
  },
  JsValue: {
    read(reader) { return __rustier_values.get(__rustier_scalar.u32.read(reader)); },
  },
  unit: {
    read() { return undefined; },
    write(_, x) {
      if (x !== null && x !== undefined) throw new TypeError("expected null or undefined");
    },
  },
  i8: __rustier_number("i8", "Int8", 1, x => (x << 24 >> 24) === x),
  u8: __rustier_number("u8", "Uint8", 1, x => (x & 255) === x),
  i16: __rustier_number("i16", "Int16", 2, x => (x << 16 >> 16) === x),
  u16: __rustier_number("u16", "Uint16", 2, x => (x & 65535) === x),
  i32: __rustier_number("i32", "Int32", 4, x => (x | 0) === x),
  u32: __rustier_number("u32", "Uint32", 4, x => (x >>> 0) === x),
  f32: __rustier_number("f32", "Float32", 4, x => {
    if (Number.isFinite(x) && !Number.isFinite(Math.fround(x)))
      throw new TypeError("number outside f32 range");
    return true;
  }),
  f64: __rustier_number("f64", "Float64", 8, () => true),
  bool: {
    read(reader) { return __rustier_scalar.u8.read(reader) !== 0; },
    convert(value) {
      if (typeof value !== "boolean") throw new TypeError("expected bool");
      return +value;
    },
    write(writer, value) {
      __rustier_scalar.u8.write(writer, this.convert(value));
    },
  },
  String: {
    read(reader) {
      if (reader.memory) {
        const ptr = reader.pointer();
        return reader.string(ptr, __rustier_scalar.u32.read(reader));
      }
      const length = __rustier_scalar.u32.read(reader);
      const start = reader.offset;
      reader.offset += length;
      return __rustier_decode_text(reader.bytes, start, length);
    },
    write(writer, value) {
      if (typeof value !== "string") throw new TypeError("expected String");
      const start = writer.offset;
      const length = value.length;
      writer.reserve(4 + length);
      writer.offset += 4;
      if (length <= 32) {
        const i = __rustier_write_ascii(writer.bytes, writer.offset, value);
        writer.offset += i;
        if (i === length) {
          writer.view.setUint32(start, length, true);
          return;
        }
        value = value.slice(i);
      }
      __rustier_text_encoder ??= new TextEncoder();
      while (value.length) {
        const { read, written } = __rustier_text_encoder.encodeInto(value, writer.bytes.subarray(writer.offset));
        writer.offset += written;
        if (read === value.length) break;
        value = value.slice(read);
        writer.reserve(Math.max(value.length, writer.bytes.length - writer.offset + 1));
      }
      writer.view.setUint32(start, writer.offset - start - 4, true);
    },
  },
};

const __rustier_recursive_scalar = {
  f32: __rustier_number("f32", "Float32", 4, x => !Number.isFinite(x) || Number.isFinite(Math.fround(x))),
  char: {
    read: __rustier_scalar.char.read,
    write(writer, value) {
      if (typeof value !== "string") throw new TypeError("expected String");
      __rustier_scalar.char.write(writer, value);
    },
  },
};

let __rustier_spare;

function __rustier_encode(type, value, inline) {
  const bytes = __rustier_spare?.bytes ?? new Uint8Array(256);
  const view = __rustier_spare?.view ?? new DataView(bytes.buffer);
  __rustier_spare = undefined;
  const writer = {
    bytes, view, offset: 0,
    reserve(count) {
      const end = this.offset + count;
      if (end > 0xffffffff) throw new RangeError("record too large");
      if (end <= this.bytes.length) return;
      const capacity = Math.min(0xffffffff, Math.max(end, this.bytes.length * 2));
      const next = __rustier_large?.length >= capacity ? __rustier_large : new Uint8Array(capacity);
      __rustier_large = undefined;
      if (this.offset) next.set(this.bytes.subarray(0, this.offset));
      this.bytes = next;
      this.view = new DataView(next.buffer);
    },
  };
  try {
    try {
      type.write(writer, value);
    } catch (error) {
      if (error !== __rustier_unknown_variant) throw error;
    }
    if (inline) {
      const result = inline(writer.bytes, writer.offset);
      if (result !== false) return result;
    }
    if (writer.bytes === bytes) return bytes.slice(0, writer.offset);
    return writer.offset === writer.bytes.length ? writer.bytes : writer.bytes.subarray(0, writer.offset);
  } finally {
    __rustier_spare = { bytes, view };
  }
}
