import{
	createRequire as __rustier_create_require
}from "node:module";
import{
	fileURLToPath as __rustier_file_url_to_path
}from "node:url";
const __rustier_exports = __rustier_create_require(
	import.meta.url
)(
	__rustier_file_url_to_path(
		new URL(
			"./bridge.node", import.meta.url
		)
	)
);
function __rustier_drop_handle(
	pointer
){
	let __rustier_drop_result;
	__rustier_drop_result= __rustier_exports.__rustier_drop_handle(pointer);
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
function __rustier_alloc_typed_array(
	type, count
){
	return{
		array: new type.constructor(
			count
		)
	};
}
function __rustier_free_typed_array(
	allocation
){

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
if(
	__rustier_exports.__rustier_facade
){
	(
		{
			__rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47
		}= __rustier_exports.__rustier_facade
	);
}else{
	__rustier_exports.__rustier_bind(
		__rustier_js_1ea269574deead5951c9c818e256b178b4541c68060bcb519d377b4673320bbf,
		__rustier_js_204b7632da865c1aabb4dc4dca85e1487df880b0e950337a1d741bfcc17588f2,
		__rustier_js_222680cf8d893d77ab0512240ea108dc94fc3ec792d5c00c0a25ff431288acd3,
		__rustier_js_6d03d1da6761bbca5cabfcb5e319c511f5bd38e1f973967f799e49aaab099855,
		__rustier_js_7160a6c4dbfa9b6e9c8b972b7b4ce5a415630f9f140f57aa376f5ddefceaa067,
		__rustier_js_91e940d7a549038d41846753166c0efd64604a47fc0eaafce1a171b97c22fd5c,
		__rustier_js_94d027860136d4d6b95f7d0a4d1c1b88cc6d7a880c189f11b7969c53ce1367e9,
		__rustier_js_afc56d2c65553b7443e9ea83581b4c1f933419fffdf1cb534e103493aca11ec6,
		__rustier_js_cfa0645cb5504d19eafa91fdb46f706443798e5e40cb6dbbec5a33e0aa66d23e,
		__rustier_js_cff6864123e96c17b61e81041279176a199308c1cc02fd9cf94b08be419f04d5,
		__rustier_js_d54045924ec8ed501f41d24fb53c440f2cb4f2dd0a0c6223aa0a3b4e05d3af90,
		__rustier_js_dcb7c25ce7631e6d7cd37869c3e7ba3579b46dfab56626cf4e1c91deb2e4c3cd,
		__rustier_js_ec16fea318b76b51a027989b86a70d427d5c9833535e686f015a1cae5dc8451c,
		__rustier_new_handle
	);
	__rustier_exports.__rustier_facade ={
		__rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47
	};
}

export function __rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(__rustier_arg_0){
	let __rustier_result;
	__rustier_result= __rustier_exports.__rustier_8a2de71ad84a48d28b2af8b881222716922d576251259aa182e35fd5463b7e47(__rustier_arg_0);
	return undefined;
}
