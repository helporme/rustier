//! Wasm transport backend.

use crate::{
    codegen::fragment::{FragmentOnce, FragmentPrint, Printer, comma_list, frag, fragment},
    codegen::runtime::JsImport,
    db::Db,
    ir::runtime::BigIntType,
    ir::runtime::Repr,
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
        use ::rustier::__private as __rustier_bridge;@
    )
}

pub(super) fn render_transport_preamble_js(
    wasm: &TransportBackendWasm,
    bin_file_path: &String,
    imports: &[JsImport<'_>],
) -> impl FragmentOnce {
    let wasm_path = format!("\"{bin_file_path}\"");
    let values = include_str!("wasm/runtime.mjs");
    let macros = (!imports.is_empty()).then(|| {
        fragment(move |p| {
            ", \"rustier:js\": {".apply(p);
            for JsImport { name, count, signatures } in imports {
                frag!(call_{name}: __rustier_values.bindImport({name}, {count}),@).apply(p);
                for (index, signature) in signatures.iter().enumerate() {
                    let output = signature.output.javascript();
                    let fixed = if signature.output.fixed_output() { "true" } else { "false" };
                    let Some(flat) = signature.flattened() else {
                        let inputs = comma_list(signature.inputs.iter().map(Repr::javascript));
                        frag!(direct_{index}_{name}: __rustier_values.bindBytes({name}, [{inputs}], {output}, {fixed}),@).apply(p);
                        continue;
                    };
                    let params = comma_list((0..flat.len()).map(|i| frag!(a_{i})));
                    let field = std::cell::Cell::new(0);
                    let args = comma_list(signature.inputs.iter().map(|ty| ty.expanded(&field)));
                    let result = if signature.output.contains_value() {
                        "__rustier_values.__rustier_js_insert(value)"
                    } else if signature.output.fixed_output() {
                        "__rustier_values.result(output, value, type, true)"
                    } else {
                        "__rustier_values.result(output, value, type, false)"
                    };
                    frag!(
                        direct_{index}_{name}: (type => (failed, output, {params}) => {{
                            try {{
                                const value = {name}({args});@
                                return ~{result};@
                            }} catch (error) {{
                                return __rustier_values.valueResult(failed, error, 1);@
                            }}
                        }})({output}),@
                    )
                    .apply(p);
                }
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
        const __rustier_imports = {{ "./rustier-wasm-rt.mjs": __rustier_values{macros} }};@
        {loading}
        const __rustier_exports = __rustier_instance.exports;@
        __rustier_values.__rustier_js_init_memory(__rustier_exports.memory);@
    )
}

pub(super) fn render_buffers_js(wasm: &TransportBackendWasm) -> impl FragmentOnce {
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
        const __rustier_buffer_allocations = new Map();@
        const __rustier_get_buffer = __rustier_buffer_allocations.get.bind(__rustier_buffer_allocations);@
        const __rustier_register_buffer = __rustier_buffer_allocations.set.bind(__rustier_buffer_allocations);@
        const __rustier_unregister_buffer = __rustier_buffer_allocations.delete.bind(__rustier_buffer_allocations);@
        const __rustier_buffer_memory = __rustier_exports.memory;@
        const __rustier_resizable_buffer = typeof __rustier_buffer_memory.toResizableBuffer === "function"
            ? __rustier_buffer_memory.toResizableBuffer.bind(__rustier_buffer_memory) : undefined;@
        let __rustier_buffer_backing;@
        function __rustier_current_buffer() {{
            if (__rustier_resizable_buffer !== undefined) {{
                __rustier_buffer_backing ??= __rustier_resizable_buffer();@
            }}
            return __rustier_buffer_backing ?? __rustier_buffer_memory.buffer;@
        }}@
        function __rustier_attach_wasm_buffer(kind, count, address, capacityBytes, align) {{
            const type = __rustier_buffer_types_by_kind[kind];@
            const bytes = count * type.size;@
            const offset = {decode_address};@
            const view = new type.constructor(__rustier_current_buffer(), offset, count);@
            __rustier_register_buffer(view, {{ address: {encode_address}, capacityBytes, align, offset, bytes, kind }});@
            return view;@
        }}@
        function __rustier_alloc_buffer(type, count) {{
            const bytes = count * type.size;@
            if (bytes > {max_bytes}) throw new RangeError("Buffer is too large for Wasm");@

            const length = {encode_len};@
            const address = __rustier_exports.__rustier_alloc_buffer_bytes(length, type.size);@
            if (!address) throw new RangeError("Could not allocate Rustier buffer");@

            try {{
                return __rustier_attach_wasm_buffer(type.kind, count, address, length, type.size);@
            }} catch (error) {{
                __rustier_exports.__rustier_free_buffer_bytes(address, length, type.size);@
                throw error;@
            }}
        }}@
        function __rustier_free_buffer(buffer) {{
            const allocation = __rustier_get_buffer(buffer);@
            if (allocation === undefined) return;@
            __rustier_unregister_buffer(buffer);@
            if (allocation.capacityBytes) {{
                __rustier_exports.__rustier_free_buffer_bytes(allocation.address, allocation.capacityBytes, allocation.align);@
            }}
        }}@
    )
}

pub(super) fn render_buffers_rs() -> impl FragmentOnce {
    frag!(
        #[unsafe(no_mangle)]@
        pub extern "C" fn __rustier_alloc_buffer_bytes(len: usize, align: u32) -> usize {{
            __rustier_bridge::allocate_buffer_bytes(len, align).expose_provenance()@
        }}@
        #[unsafe(no_mangle)]@
        pub unsafe extern "C" fn __rustier_free_buffer_bytes(address: usize, capacity_bytes: usize, align: u32) {{
            unsafe {{
                __rustier_bridge::free_buffer_bytes(
                    ::std::ptr::with_exposed_provenance_mut(address), capacity_bytes, align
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
        let env = "__rustier_bridge::env()";
        let body = fragment(|p| render_body(env, &arguments, p));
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
                        TransportTypeRs::JsValue | TransportTypeRs::String => {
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
                                __rustier_bridge::clone_from_raw(__rustier_raw_{index})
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
                    TransportTypeRs::JsValue => {
                        frag!(
                            let __rustier_handle_{index}: ::rustier::JsValue = unsafe {{
                                __rustier_bridge::clone_from_raw(
                                    __rustier_raw_{index}
                                )
                            }}.into();@
                        )
                        .apply(p);
                    }
                }
            }
        });
        let export = fragment(|p| match function.ret_type(db) {
            TransportTypeRs::String => frag!(__rustier_bridge::into_raw(
                __rustier_bridge::SysValue::string({ env }, &__rustier_output)
            ))
            .apply(p),
            TransportTypeRs::Void => frag!(()).apply(p),
            kind @ (TransportTypeRs::I128 | TransportTypeRs::U128) => {
                frag!(__rustier_bridge::into_raw(
                    __rustier_bridge::SysValue::{kind.rust_name()}({ env }, __rustier_output)
                ))
                .apply(p)
            }
            TransportTypeRs::F64
            | TransportTypeRs::Bool
            | TransportTypeRs::Usize
            | TransportTypeRs::I64
            | TransportTypeRs::U64 => frag!(__rustier_output).apply(p),
            TransportTypeRs::JsValue => {
                frag!(__rustier_bridge::into_raw(__rustier_output.into())).apply(p)
            }
        });
        let ret = match function.ret_type(db) {
            TransportTypeRs::I128
            | TransportTypeRs::U128
            | TransportTypeRs::JsValue
            | TransportTypeRs::String => "u32",
            ty => ty.rust_name(),
        };
        let unwrap = function.can_return_error(db).then(|| {
            frag!(
                let __rustier_output = match __rustier_output {{
                    Ok(value) => value,
                    Err(error) => {{
                        __rustier_bridge::set_error(error);@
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
                if matches!(type_, TransportTypeRs::JsValue | TransportTypeRs::String) {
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
                    if matches!(ty, TransportTypeRs::JsValue | TransportTypeRs::String) {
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
                        TransportTypeRs::JsValue | TransportTypeRs::String => {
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

        if function
            .inputs(db)
            .iter()
            .any(|type_| matches!(type_, TransportTypeRs::JsValue | TransportTypeRs::String))
        {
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
