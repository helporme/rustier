use crate::JsValueType;

// This import-module name must match the key generated in rustier_compiler's codegen/transport/wasm.rs.
#[link(wasm_import_module = "./rustier-wasm-rt.mjs")]
unsafe extern "C" {
    pub fn __rustier_js_set_error(ptr: *const u8, len: usize);
    pub fn __rustier_js_new_number(value: f64) -> u32;
    pub fn __rustier_js_new_i64(value: i64) -> u32;
    pub fn __rustier_js_new_u64(value: u64) -> u32;
    pub fn __rustier_js_i64(handle: u32, invalid: *mut u8) -> i64;
    pub fn __rustier_js_u64(handle: u32, invalid: *mut u8) -> u64;
    pub fn __rustier_js_new_i128(low: u64, high: i64) -> u32;
    pub fn __rustier_js_new_u128(low: u64, high: u64) -> u32;
    pub fn __rustier_js_bigint_two_words(handle: u32, words: *mut [u64; 2]) -> i32;
    pub fn __rustier_js_new_string(ptr: *const u8, len: usize) -> u32;
    pub fn __rustier_js_new_boolean(value: bool) -> u32;
    pub fn __rustier_js_new_symbol(ptr: *const u8, len: usize, has_description: bool) -> u32;
    pub fn __rustier_js_null() -> u32;
    pub fn __rustier_js_undefined() -> u32;
    pub fn __rustier_js_new_object() -> u32;
    pub fn __rustier_js_type_of(handle: u32) -> JsValueType;
    pub fn __rustier_js_number(handle: u32) -> f64;
    pub fn __rustier_js_boolean(handle: u32) -> bool;
    pub fn __rustier_js_string_encode(handle: u32) -> u32;
    pub fn __rustier_js_string_into(handle: u32, ptr: *mut u8, len: usize, failed: *mut u32)
    -> u32;
    pub fn __rustier_js_buffer_length(handle: u32) -> f64;
    pub fn __rustier_js_buffer_copy(handle: u32, ptr: *mut u8, len: usize);
    pub fn __rustier_js_read_buffer(handle: u32, fields: *mut [usize; 2]) -> u32;
    pub fn __rustier_js_attach_buffer(
        kind: u32,
        len: usize,
        address: usize,
        capacity_bytes: usize,
        align: u32,
        failed: *mut u32,
    ) -> u32;
    pub fn __rustier_js_free_buffer(handle: u32);
    pub fn __rustier_js_exception_message(handle: u32) -> u32;
    pub fn __rustier_js_clone_ref(handle: u32) -> u32;
    pub fn __rustier_js_drop_ref(handle: u32);
}
