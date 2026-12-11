const __rustier_values =(() => {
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

  function __rustier_js_read_typed_array(handle, ptr) {
    const allocation = values[handle >>> 0];
    const offset = memoryIndex(ptr);
    const view = new DataView(memory.buffer);
    view.setBigUint64(offset, BigInt(allocation.offset), true);
    view.setBigUint64(offset + 8, BigInt(allocation.bytes), true);
    view.setBigUint64(offset + 16, BigInt(allocation.kind), true);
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
    __rustier_js_type_of,
    __rustier_js_number,
    __rustier_js_boolean,
    __rustier_js_string_encode,
    __rustier_js_buffer_length,
    __rustier_js_buffer_copy,
    __rustier_js_read_typed_array,
    __rustier_js_exception_message,
    __rustier_js_clone_ref,
    __rustier_js_take,
    __rustier_js_drop_ref,
  };
})()
;
const __rustier_imports ={
	"./rustier-wasm-rt.mjs": __rustier_values, "rustier:js": {call___rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf: __rustier_values.bindImport(
		__rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf
	),
	call___rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2: __rustier_values.bindImport(
		__rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2
	),
	call___rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3: __rustier_values.bindImport(
		__rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3
	),
	call___rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855: __rustier_values.bindImport(
		__rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855
	),
	call___rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067: __rustier_values.bindImport(
		__rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067
	),
	call___rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c: __rustier_values.bindImport(
		__rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c
	),
	call___rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9: __rustier_values.bindImport(
		__rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9
	),
	call___rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6: __rustier_values.bindImport(
		__rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6
	),
	call___rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e: __rustier_values.bindImport(
		__rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e
	),
	call___rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5: __rustier_values.bindImport(
		__rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5
	),
	call___rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90: __rustier_values.bindImport(
		__rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90
	),
	call___rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd: __rustier_values.bindImport(
		__rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd
	),
	call___rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c: __rustier_values.bindImport(
		__rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c
	),
	call___rustier_new_handle: __rustier_values.bindImport(
		__rustier_new_handle
	),
	}
};
import{
	readFileSync as __rustier_read_file
}from "node:fs";
const __rustier_instance = new WebAssembly.Instance(
	new WebAssembly.Module(
		__rustier_read_file(
			new URL(
				"./bridge.wasm", import.meta.url
			)
		)
	), __rustier_imports
);
const __rustier_exports = __rustier_instance.exports;
__rustier_values.__rustier_js_init_memory(
	__rustier_exports.memory
);
function __rustier_drop_handle(
	pointer
){
	let __rustier_drop_result;
	{
		const result = __rustier_exports.__rustier_drop_handle(
			Number(
				pointer
			)
		);
		__rustier_drop_result=undefined;
	}
}
const __rustier_handle_key = Symbol();
const __rustier_handle_finalizer = new FinalizationRegistry(__rustier_drop_handle);
const __rustier_handles = new WeakSet();
const __rustier_has_handle = __rustier_handles.has.bind(__rustier_handles);
const __rustier_register_handle = __rustier_handles.add.bind(__rustier_handles);
const __rustier_define_pointer = Object.defineProperty;
const __rustier_pointer_bigint = BigInt;

function __rustier_new_handle(pointer) {
  return new Rs(__rustier_pointer_bigint(pointer), __rustier_handle_key);
}

class Rs {
  constructor(pointer, key) {
    if (key !== __rustier_handle_key) {
      throw new TypeError('Rust handles can only be created by Rust');
    }

    __rustier_define_pointer(this, ' __UNSAFE_ptr', { __proto__: null, value: pointer });
    __rustier_register_handle(this);
    __rustier_handle_finalizer.register(this, pointer);
  }
}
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
let __rustier_typed_array_memory;
function __rustier_alloc_typed_array(
	type, count
){
	const bytes = count * type.size;
	if(
		bytes >0x7fffffff
	)throw new RangeError(
		"Typed array is too large for Wasm"
	);
	if(
		__rustier_typed_array_memory === undefined
	){
		const memory = __rustier_exports.memory;
		if(
			typeof memory.toResizableBuffer !== "function"
		){
			throw new Error(
				"Rustier Wasm alloc requires WebAssembly.Memory.toResizableBuffer()"
			);
		}__rustier_typed_array_memory = memory.toResizableBuffer();
	}const length =bytes;
	const address = __rustier_exports.__rustier_alloc_array_bytes(
		length
	);
	const offset =address >>> 0;
	if(
		offset === 0
	)throw new RangeError(
		"Could not allocate Rustier typed array"
	);
	try{
		const array = new type.constructor(
			__rustier_typed_array_memory, offset, count
		);
		return{
			array, address, length, offset, bytes, kind: type.kind
		};
	}catch(
		error
	){
		__rustier_exports.__rustier_free_array_bytes(
			address, length
		);
		throw error;
	}
}
function __rustier_free_typed_array(
	allocation
){
	__rustier_exports.__rustier_free_array_bytes(
		allocation.address, allocation.length
	);
}
function __rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf(
	__rustier_input_0
){
	return __rustier_get_typed_array((__rustier_input_0))
}
function __rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2(
	__rustier_input_0,
	__rustier_input_1,
	__rustier_input_2
){
	Object.defineProperty((__rustier_input_0), (__rustier_input_1), {__proto__: null, value: (__rustier_input_2), writable: true, enumerable: true, configurable: true})
}
function __rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3(
	__rustier_input_0,
	__rustier_input_1
){
	return Array.isArray((__rustier_input_0)) ? (__rustier_input_1).length : null
}
function __rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855(
	__rustier_input_0,
	__rustier_input_1
){
	return Object.getOwnPropertyDescriptor((__rustier_input_0), (__rustier_input_1))
}
function __rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067(
	__rustier_input_0
){
	return Array.from(Map.prototype.entries.call((__rustier_input_0)))
}
function __rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c(
	__rustier_input_0
){
	return new Map((__rustier_input_0))
}
function __rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9(
	__rustier_input_0
){
	const obj = (__rustier_input_0);
	if (obj === null || typeof obj !== "object") throw new TypeError("expected a record");
	const proto = Object.getPrototypeOf(obj);
	if (proto !== null && Object.getPrototypeOf(proto) !== null) throw new TypeError("expected a record");
	return Object.entries(obj);
}
function __rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6(
	__rustier_input_0
){
	return Array.from(Set.prototype.values.call((__rustier_input_0)))
}
function __rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e(
	__rustier_input_0
){
	return (__rustier_input_0)
}
function __rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5(
	__rustier_input_0
){
	const value = (__rustier_input_0);
	if (__rustier_has_handle(value)) {return value[" __UNSAFE_ptr"];}
}
function __rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90(
	__rustier_input_0
){
	return new Set((__rustier_input_0))
}
function __rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd(

){
	return []
}
function __rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c(
	__rustier_input_0,
	__rustier_input_1
){
	const d = (__rustier_input_0);
	return Object.hasOwn(d, "value") ? d.value
	: d.get === undefined ? undefined : Reflect.apply(d.get, (__rustier_input_1), []);
}

export function __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(__rustier_arg_0){
	let __rustier_result;
	{
		const handles =[];
		try{
			handles.push(
				__rustier_values.__rustier_js_insert(
					__rustier_arg_0
				)
			);
			const result = __rustier_exports.__rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(
				handles[0]
			);
			__rustier_result=undefined;
		}finally{
			for(
				const handle of handles
			)__rustier_values.__rustier_js_drop_ref(
				handle
			);
		}
	}
	return undefined;
}
