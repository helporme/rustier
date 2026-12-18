
function __rustier_record_callback(fn, inputs, output) {
  if (!inputs) return (...args) => __rustier_encode(output, fn(...args));
  return function (bytes) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const reader = { view, bytes, offset: 0 };
    const value = inputs.length === 1
      ? fn(inputs[0].read(reader))
      : fn(...inputs.map(type => type.read(reader)));
    return output ? __rustier_encode(output, value) : value;
  };
}

function __rustier_own(object, key, optional) {
  const d = Object.getOwnPropertyDescriptor(object, key);
  if (!d && optional) return undefined;
  if (!d) throw new TypeError(`missing required field \`${key}\``);
  return Object.hasOwn(d, "value") ? d.value
    : d.get === undefined ? undefined : Reflect.apply(d.get, object, []);
}

function __rustier_optional(item) {
  return {
    optional: true,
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

function __rustier_fixed(length, item, fields) {
  return {
    read(reader) {
      const out = Object.setPrototypeOf(new Array(length), null);
      for (let i = 0; i < length; i++) out[i] = (item ?? fields[i]).read(reader);
      return Object.setPrototypeOf(out, Array.prototype);
    },
    write(writer, value) {
      if (!Array.isArray(value)) throw new TypeError("expected an array");
      const actual = value.length;
      if (actual !== length) throw new TypeError(`expected array length ${length}, got ${actual}`);
      for (let i = 0; i < length; i++) (item ?? fields[i]).write(writer, value[i]);
    },
  };
}

function __rustier_list(item) {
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
      const out = new Array(length);
      Object.setPrototypeOf(out, null);
      for (let i = 0; i < length; i++) out[i] = item.read(reader);
      return Object.setPrototypeOf(out, Array.prototype);
    },
    write(writer, value) {
      if (!Array.isArray(value)) throw new TypeError("expected an array");
      const length = value.length;
      __rustier_scalar.u32.write(writer, length);
      for (let i = 0; i < length; i++) item.write(writer, value[i]);
    },
  };
}

function __rustier_number(name, kind, size, valid) {
  const get = DataView.prototype["get" + kind];
  const set = DataView.prototype["set" + kind];
  return {
    read(reader) {
      const offset = reader.offset;
      reader.offset += size;
      return get.call(reader.view, offset, true);
    },
    write(writer, x) {
      if (typeof x !== "number" || !valid(x)) throw new TypeError(`expected ${name}`);
      writer.reserve(size);
      set.call(writer.view, writer.offset, x, true);
      writer.offset += size;
    },
  };
}

function __rustier_bigint(name, size, narrow) {
  return {
    read(reader) {
      const { view, offset } = reader;
      reader.offset += size;
      if (size === 4) return narrow(32, BigInt(view.getUint32(offset, true)));
      const low = view.getBigUint64(offset, true);
      if (size === 8) return narrow(64, low);
      return narrow(128, low | (view.getBigUint64(offset + 8, true) << 64n));
    },
    write(writer, x) {
      if (typeof x !== "bigint" || narrow(8 * size, x) !== x) throw new TypeError(`expected ${name}`);
      writer.reserve(size);
      const { view, offset } = writer;
      writer.offset += size;
      if (size === 4) view.setUint32(offset, Number(x), true);
      else view.setBigUint64(offset, x, true);
      if (size === 16) view.setBigUint64(offset + 8, x >> 64n, true);
    },
  };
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
    write(writer, value) {
      if (typeof value !== "boolean") throw new TypeError("expected bool");
      __rustier_scalar.u8.write(writer, +value);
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
      reader.decoder ??= new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
      return reader.decoder.decode(reader.bytes.subarray(start, reader.offset));
    },
    write(writer, value) {
      if (typeof value !== "string") throw new TypeError("expected String");
      writer.encoder ??= new TextEncoder();
      const bytes = writer.encoder.encode(value);
      __rustier_scalar.u32.write(writer, bytes.length);
      writer.reserve(bytes.length);
      writer.bytes.set(bytes, writer.offset);
      writer.offset += bytes.length;
    },
  },
};

function __rustier_encode(type, value) {
  const bytes = new Uint8Array(256);
  const writer = {
    bytes, view: new DataView(bytes.buffer), offset: 0,
    reserve(count) {
      const end = this.offset + count;
      if (end > 0xffffffff) throw new RangeError("record too large");
      if (end <= this.bytes.length) return;
      const next = new Uint8Array(Math.max(end, this.bytes.length * 2));
      next.set(this.bytes);
      this.bytes = next;
      this.view = new DataView(next.buffer);
    },
  };
  type.write(writer, value);
  return writer.bytes.subarray(0, writer.offset);
}
