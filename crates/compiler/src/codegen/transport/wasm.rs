//! Wasm transport backend.

use crate::{
    codegen::fragment::{FragmentOnce, FragmentPrint, Printer, comma_list, frag, fragment},
    db::Db,
    ir::runtime::BigIntType,
    ir::transport::{TransportFunction, TransportTypeJs, TransportTypeRs},
};

/// WebAssembly transport configuration.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TransportBackendWasm {
    /// Whether the Wasm module uses 64-bit pointers and memory.
    pub mem64: bool,
    pub import: WasmImport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WasmImport {
    /// Fetch and asynchronously instantiate a Wasm binary.
    Fetch,
    /// Read a local Wasm binary with Node.js and instantiate synchronously.
    NodeJs,
    /// Import a bundler-provided `WebAssembly.Module` as the default export.
    Module,
}

pub(super) fn render_transport_preamble_rs() -> impl FragmentOnce {
    frag!(
        use ::rustier_runtime::transport::{{JsEnvHandle as __RustierEnvHandle, JsValueHandle as __RustierValueHandle}};@
    )
}

pub(super) fn render_transport_preamble_js(
    wasm: &TransportBackendWasm,
    bin_file_path: &String,
    imports: &[&str],
) -> impl FragmentOnce {
    let wasm_path = format!("\"{bin_file_path}\"");
    let values = include_str!("wasm/runtime.mjs");
    let macros = (!imports.is_empty()).then(|| {
        fragment(move |p| {
            ", \"rustier:js\": {".apply(p);
            for name in imports {
                frag!(call_{name}: __rustier_values.bindImport({name}),@).apply(p);
            }
            "}".apply(p);
        })
    });

    let loading = fragment(move |p| {
        match wasm.import {
            WasmImport::Fetch => frag!(
                const {{ instance: __rustier_instance }} = await WebAssembly.instantiate(
                    await (await fetch(new URL({wasm_path}, import.meta.url))).arrayBuffer(),
                    __rustier_imports
                );@
            ).apply(p),

            WasmImport::NodeJs => frag!(
                import {{ readFileSync as __rustier_read_file }} from "node:fs";@
                const __rustier_instance = new WebAssembly.Instance(
                    new WebAssembly.Module(__rustier_read_file(new URL({wasm_path}, import.meta.url))),
                    __rustier_imports
                );@
            ).apply(p),

            WasmImport::Module => frag!(
                import __rustier_module from ~{wasm_path};@
                const __rustier_instance = new WebAssembly.Instance(__rustier_module, __rustier_imports);@
            ).apply(p),
        }
    });

    // The import-module key must match the #[link] name in rustier/src/transport/wasm.rs.
    frag!(
        const __rustier_values = {values};@
        const __rustier_can_read_own_directly = () => false;@
        const __rustier_imports = {{ "./rustier-wasm-rt.mjs": __rustier_values{macros} }};@
        {loading}
        const __rustier_exports = __rustier_instance.exports;@
        __rustier_values.__rustier_js_init_memory(__rustier_exports.memory);@
    )
}

pub(super) fn render_typed_arrays_js(wasm: &TransportBackendWasm) -> impl FragmentOnce {
    let max_bytes = if wasm.mem64 {
        "Number.MAX_SAFE_INTEGER"
    } else {
        "0x7fffffff"
    };
    let encode_len = if wasm.mem64 { "BigInt(bytes)" } else { "bytes" };
    let encode_address = if wasm.mem64 { "address" } else { "offset" };
    let decode_address = if wasm.mem64 {
        "Number(address)"
    } else {
        "Number(address) >>> 0"
    };

    frag!(
        const __rustier_array_types_by_kind = [...__rustier_array_types.values()];@
        const __rustier_array_allocations = new Map();@
        const __rustier_get_typed_array = __rustier_array_allocations.get.bind(__rustier_array_allocations);@
        const __rustier_register_typed_array = __rustier_array_allocations.set.bind(__rustier_array_allocations);@
        const __rustier_unregister_typed_array = __rustier_array_allocations.delete.bind(__rustier_array_allocations);@
        const __rustier_array_memory = __rustier_exports.memory;@
        const __rustier_resizable_array_memory = typeof __rustier_array_memory.toResizableBuffer === "function"
            ? __rustier_array_memory.toResizableBuffer.bind(__rustier_array_memory) : undefined;@
        let __rustier_typed_array_memory;@
        function __rustier_view_typed_array(type, count, address) {{
            const bytes = count * type.size;@
            const length = {encode_len};@
            const offset = {decode_address};@
            if (__rustier_resizable_array_memory !== undefined) {{
                __rustier_typed_array_memory ??= __rustier_resizable_array_memory();@
            }}
            const buffer = __rustier_typed_array_memory ?? __rustier_array_memory.buffer;@
            const array = new type.constructor(buffer, offset, count);@
            return {{ array, address: {encode_address}, length, offset, bytes, kind: type.kind, type, count }};@
        }}@
        function __rustier_attach_wasm_typed_array(kind, count, address) {{
            const allocation = __rustier_view_typed_array(__rustier_array_types_by_kind[kind], Number(count), address);@
            __rustier_register_typed_array(allocation.array, allocation);@
            return allocation.array;@
        }}@
        function __rustier_alloc_typed_array(type, count) {{
            const bytes = count * type.size;@
            if (bytes > {max_bytes}) throw new RangeError("Typed array is too large for Wasm");@

            const length = {encode_len};@
            const address = __rustier_exports.__rustier_alloc_array_bytes(length);@
            if (!address) throw new RangeError("Could not allocate Rustier typed array");@

            try {{
                const allocation = __rustier_view_typed_array(type, count, address);@
                __rustier_register_typed_array(allocation.array, allocation);@
                return allocation.array;@
            }} catch (error) {{
                __rustier_exports.__rustier_free_array_bytes(address, length);@
                throw error;@
            }}
        }}@
        function __rustier_current_typed_array(array) {{
            const allocation = __rustier_get_typed_array(array);@
            const buffer = __rustier_typed_array_memory ?? __rustier_array_memory.buffer;@
            if (allocation.array.buffer !== buffer) {{
                allocation.array = new allocation.type.constructor(buffer, allocation.offset, allocation.count);@
            }}@
            return allocation.array;@
        }}@
        function __rustier_free_typed_array(array) {{
            const allocation = __rustier_get_typed_array(array);@
            if (allocation === undefined) return;@
            __rustier_unregister_typed_array(array);@
            __rustier_exports.__rustier_free_array_bytes(allocation.address, allocation.length);@
        }}@
    )
}

pub(super) fn render_typed_arrays_rs() -> impl FragmentOnce {
    frag!(
        #[unsafe(no_mangle)]@
        pub extern "C" fn __rustier_alloc_array_bytes(len: usize) -> usize {{
            ::rustier_runtime::transport::wasm::allocate_typed_array_bytes(len).expose_provenance()@
        }}@
        #[unsafe(no_mangle)]@
        pub unsafe extern "C" fn __rustier_free_array_bytes(address: usize, len: usize) {{
            unsafe {{
                ::rustier_runtime::transport::wasm::free_typed_array_bytes(
                    ::std::ptr::with_exposed_provenance_mut(address), len
                )
            }}@
        }}@
    )
}

impl TransportBackendWasm {
    pub(super) fn render_rs_adapter_with_body<'db>(
        &self,
        function: TransportFunction<'db>,
        db: &'db dyn Db,
        render_body: impl FnOnce(&str, &[String], &mut Printer),
    ) -> String {
        let name = function.symbol(db);
        let arguments: Vec<_> = function
            .inputs(db)
            .iter()
            .enumerate()
            .map(|(index, _)| format!("__rustier_handle_{index}"))
            .collect();
        let env = frag!(unsafe { { __RustierEnvHandle::from_raw(0) } }).print();
        let body = fragment(|p| render_body(&env, &arguments, p));
        let params = comma_list(
            function
                .inputs(db)
                .iter()
                .enumerate()
                .filter(|&(_, ty)| *ty != TransportTypeRs::Void)
                .map(|(index, ty)| {
                    fragment(move |p| match ty {
                        TransportTypeRs::I128 | TransportTypeRs::U128 => {
                            frag!(__rustier_low_{index}: u64, ~__rustier_high_{index}: u64).apply(p)
                        }
                        TransportTypeRs::Bool
                        | TransportTypeRs::F64
                        | TransportTypeRs::Usize
                        | TransportTypeRs::I64
                        | TransportTypeRs::U64 => {
                            frag!(__rustier_raw_{index}: ~{ty.rust_name()}).apply(p)
                        }
                        TransportTypeRs::JsValueHandle | TransportTypeRs::String => {
                            frag!(__rustier_raw_{index}: u32).apply(p)
                        }
                        TransportTypeRs::Void => unreachable!(),
                    })
                }),
        );
        let conversions = fragment(|p| {
            for (index, type_) in function.inputs(db).iter().enumerate() {
                match type_ {
                    TransportTypeRs::String => {
                        frag!(
                            let __rustier_handle_{index} = unsafe {{
                                __RustierValueHandle::clone_from_raw(__rustier_raw_{index})
                            }}.to_string().expect("Expected a JavaScript string");@
                        )
                        .apply(p);
                    }
                    TransportTypeRs::Void => {
                        frag!(let __rustier_handle_{index} = ();@).apply(p);
                    }
                    TransportTypeRs::I128 | TransportTypeRs::U128 => {
                        let ty = type_.rust_name();
                        frag!(
                            let __rustier_handle_{index} = ({ty}::from(__rustier_high_{index}) << 64) | {ty}::from(__rustier_low_{index});@
                        ).apply(p);
                    }
                    TransportTypeRs::F64
                    | TransportTypeRs::Bool
                    | TransportTypeRs::Usize
                    | TransportTypeRs::I64
                    | TransportTypeRs::U64 => {
                        frag!(let __rustier_handle_{index} = __rustier_raw_{index};@).apply(p);
                    }
                    TransportTypeRs::JsValueHandle => {
                        frag!(
                            let __rustier_handle_{index} = unsafe {{
                                __RustierValueHandle::clone_from_raw(
                                    __rustier_raw_{index}
                                )
                            }};@
                        )
                        .apply(p);
                    }
                }
            }
        });
        let export = fragment(|p| match function.ret_type(db) {
            TransportTypeRs::String => {
                frag!({ &env }.new_string(&__rustier_output).into_raw()).apply(p)
            }
            TransportTypeRs::Void => frag!(()).apply(p),
            ty @ (TransportTypeRs::I128 | TransportTypeRs::U128) => {
                frag!({&env}.new_{ty.rust_name()}(__rustier_output).into_raw()).apply(p)
            }
            TransportTypeRs::F64
            | TransportTypeRs::Bool
            | TransportTypeRs::Usize
            | TransportTypeRs::I64
            | TransportTypeRs::U64 => frag!(__rustier_output).apply(p),
            TransportTypeRs::JsValueHandle => frag!(__rustier_output.into_raw()).apply(p),
        });
        let ret = match function.ret_type(db) {
            TransportTypeRs::I128
            | TransportTypeRs::U128
            | TransportTypeRs::JsValueHandle
            | TransportTypeRs::String => "u32",
            ty => ty.rust_name(),
        };
        let unwrap = function.can_return_error(db).then(|| {
            frag!(
                let __rustier_output = match __rustier_output {{
                    Ok(value) => value,
                    Err(error) => {{
                        {&env}.set_error(error);@
                        return ::std::default::Default::default();@
                    }}
                }};@
            )
        });

        frag!(
            #[unsafe(no_mangle)]@
            pub unsafe extern "C" fn ~{name}({params}) -> {ret} ~{"{\n"}
                {conversions}@
                let __rustier_output = {"{\n"}{body}{"\n};"}@@
                {unwrap}
                {export}
            {"\n}"}
        )
        .print()
    }

    pub(super) fn render_js_ffi_call_stmt<'db>(
        &self,
        function: TransportFunction<'db>,
        db: &'db dyn Db,
        arguments: &[String],
        result_var: &str,
    ) -> String {
        let name = function.symbol(db);
        let inputs = fragment(|p| {
            for (type_, argument) in function.inputs(db).iter().zip(arguments) {
                if matches!(
                    type_,
                    TransportTypeRs::JsValueHandle | TransportTypeRs::String
                ) {
                    frag!(handles.push(__rustier_values.__rustier_js_insert({argument}));@)
                        .apply(p);
                }
            }
        });
        let result = fragment(|p| match function.ret_type(db).js() {
            TransportTypeJs::Boolean => frag!(Boolean(result)).apply(p),
            TransportTypeJs::Undefined => frag!(undefined).apply(p),
            TransportTypeJs::Number | TransportTypeJs::BigInt(BigIntType::I64) => {
                frag!(result).apply(p)
            }
            TransportTypeJs::BigInt(BigIntType::Usize) if !self.mem64 => {
                frag!(BigInt(result >>> 0)).apply(p);
            }
            TransportTypeJs::BigInt(BigIntType::U64 | BigIntType::Usize) => {
                frag!(BigInt.asUintN(64, result)).apply(p);
            }
            TransportTypeJs::Any
            | TransportTypeJs::String
            | TransportTypeJs::BigInt(BigIntType::I128 | BigIntType::U128) => {
                frag!(__rustier_values.__rustier_js_take(result)).apply(p)
            }
        });
        let mut handle_index = 0;
        let call_arguments = comma_list(
            function
                .inputs(db)
                .iter()
                .zip(arguments)
                .filter(|&(ty, _)| *ty != TransportTypeRs::Void)
                .map(|(ty, argument)| {
                    let index = handle_index;
                    if matches!(ty, TransportTypeRs::JsValueHandle | TransportTypeRs::String) {
                        handle_index += 1;
                    }

                    fragment(move |p| match ty {
                        TransportTypeRs::I128 | TransportTypeRs::U128 => {
                            frag!({argument}, ~{argument} >> {"64n"}).apply(p);
                        }
                        TransportTypeRs::Usize if !self.mem64 => {
                            frag!(Number({ argument })).apply(p)
                        }
                        TransportTypeRs::F64
                        | TransportTypeRs::Bool
                        | TransportTypeRs::Usize
                        | TransportTypeRs::I64
                        | TransportTypeRs::U64 => frag!({ argument }).apply(p),
                        TransportTypeRs::JsValueHandle | TransportTypeRs::String => {
                            frag!(handles[{ index }]).apply(p);
                        }
                        TransportTypeRs::Void => unreachable!(),
                    })
                }),
        );

        let check_error = function.can_return_error(db).then(|| {
            frag!(
                __rustier_values.__rustier_js_check_error();@
            )
        });
        let call = frag!(
            const result = __rustier_exports.{name}({call_arguments});@
            {check_error}
            {result_var} = {result};@
        );

        if function.inputs(db).iter().any(|type_| {
            matches!(
                type_,
                TransportTypeRs::JsValueHandle | TransportTypeRs::String
            )
        }) {
            frag!(
                {{
                    const handles = [];@
                    try {{
                        {inputs}
                        {call}
                    }} finally {{
                        for (const handle of handles) __rustier_values.__rustier_js_drop_ref(handle);@
                    }}
                }}
            )
            .print()
        } else {
            frag!({ { { call } } }).print()
        }
    }
}
