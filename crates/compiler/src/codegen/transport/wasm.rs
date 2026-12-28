//! Wasm transport backend.

use crate::{
    codegen::fragment::{FragmentOnce, FragmentPrint, Printer, comma_list, frag, fragment},
    codegen::runtime::JsImport,
    db::Db,
    ir::runtime::BigIntType,
    ir::runtime::Repr,
    ir::transport::{TransportFunction, TransportTypeJs, TransportTypeRs as T},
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
    Manual,
}

pub(super) fn render_transport_preamble_rs() -> impl FragmentOnce {
    frag!(
        use ::rustier::abi as __rustier_bridge;@

        #[link(wasm_import_module = "./rustier-wasm-rt.mjs")]@
        unsafe extern "C" {{
            fn __rustier_js_panic(ptr: *const u8, len: usize);@
        }}@

        #[unsafe(no_mangle)]@
        pub extern "C" fn __rustier_install_panic_hook() {{
            ::std::panic::set_hook(::std::boxed::Box::new(|info| {{
                let message = info.to_string();@
                unsafe {{ __rustier_js_panic(message.as_ptr(), message.len()); }}@
            }}));@
        }}@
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
            for JsImport { name, count, output: mode, signatures } in imports {
                let discard = *mode == rustier_js_syntax::JsOutput::Discard;
                let ignore = discard.then_some(frag!(, () => 0));
                frag!(call_{name}: __rustier_values.bindImport({name}, {count}{ignore}),@).apply(p);
                for (index, signature) in signatures.iter().enumerate() {
                    let output = fragment(move |p| {
                        if discard {
                            "null".apply(p);
                        } else if signature.keep_value() {
                            frag!(__rustier_scalar.JsValue).apply(p);
                        } else {
                            signature.output.javascript().apply(p);
                        }
                    });
                    let fixed = if signature.output.fixed_output() { "true" } else { "false" };
                    let Some(flat) = signature.flattened() else {
                        let inputs = comma_list(signature.inputs.iter().map(Repr::javascript));
                        frag!(direct_{index}_{name}: __rustier_values.bindBytes({name}, [{inputs}], {output}, {fixed}),@).apply(p);
                        continue;
                    };
                    let params = comma_list((0..flat.len()).map(|i| frag!(a_{i})));
                    let field = std::cell::Cell::new(0);
                    let args = comma_list(signature.inputs.iter().map(|ty| ty.expanded(&field)));
                    let direct = signature.output.wasm_result(*mode);
                    let inline = !signature.output.fixed_output() && !signature.output.contains_value();
                    let dst = direct.is_none().then_some("output,");
                    let capacity = inline.then_some("capacity,");
                    let result = match &signature.output {
                        _ if discard => "0",
                        _ if direct.is_some() => "type.convert(value)",
                        Repr::Scalar("String") => "__rustier_values.stringResult(output, capacity, value)",
                        _ if inline => "__rustier_values.recordResult(output, capacity, type, value)",
                        Repr::Scalar("JsValue") => "__rustier_values.__rustier_js_insert(value)",
                        _ => "__rustier_values.result(output, value, type, true)",
                    };
                    let fail = fragment(|p| match direct {
                        Some(ty) => {
                            let zero = if matches!(ty, "i64" | "u64") { "0n" } else { "0" };
                            frag!(__rustier_values.fail(failed, error);@ return ~{zero};@).apply(p);
                        }
                        None => frag!(return __rustier_values.valueResult(failed, error, 1);@).apply(p),
                    });
                    frag!(
                        direct_{index}_{name}: (type => (failed, {dst}{capacity}{params}) => {{
                            try {{
                                const value = {name}({args});@
                                return ~{result};@
                            }} catch (error) {{
                                {fail}
                            }}
                        }})({output}),@
                    )
                    .apply(p);
                }
            }
            "}".apply(p);
        })
    });

    let initialize = frag!(
        __rustier_values.__rustier_js_init_memory(__rustier_instance.exports.memory);@
        __rustier_instance.exports.__rustier_install_panic_hook();@
    );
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

            WasmImport::Manual => return frag!(
                export const wasmUrl = typeof URL === "undefined"
                    ? import.meta.url.slice(0, import.meta.url.lastIndexOf("/") + 1) + {&wasm_path}
                    : new URL({&wasm_path}, import.meta.url).href;@
                const __rustier_pending = new Proxy({{}}, {{
                    get() {{ throw new Error("Call initSync(module) before using Rustier"); }}
                }});@
                let __rustier_exports = __rustier_pending;@
                export function initSync(module) {{
                    if (__rustier_exports !== __rustier_pending) return;@
                    const __rustier_instance = new WebAssembly.Instance(module, __rustier_imports);@
                    {initialize}
                    __rustier_exports = __rustier_instance.exports;@
                }}@
            ).apply(p),
        }
        frag!(
            const __rustier_exports = __rustier_instance.exports;@
            {initialize}
        )
        .apply(p);
    });

    let node_buffer = fragment(move |p| match wasm.import {
        WasmImport::NodeJs => {
            frag!(import {{ Buffer as __rustier_node_buffer }} from "node:buffer";@).apply(p)
        }
        _ => frag!(const __rustier_node_buffer = undefined;@).apply(p),
    });

    // The import-module key must match the #[link] name in rustier/src/transport/wasm.rs.
    frag!(
        {node_buffer}
        const __rustier_values = {values};@
        const __rustier_imports = {{ "./rustier-wasm-rt.mjs": __rustier_values{macros} }};@
        {loading}
        function __rustier_call_void(fn, ...args) {{
            try {{
                fn(...args);@
            }} catch (error) {{
                __rustier_values.__rustier_js_check_error();@
                throw error;@
            }}
        }}@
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
        const __rustier_lookup_buffer = __rustier_buffer_allocations.get.bind(__rustier_buffer_allocations);@
        const __rustier_register_buffer = __rustier_buffer_allocations.set.bind(__rustier_buffer_allocations);@
        const __rustier_unregister_buffer = __rustier_buffer_allocations.delete.bind(__rustier_buffer_allocations);@
        let __rustier_recent_buffer;@
        function __rustier_get_buffer(view) {{
            const recent = __rustier_recent_buffer;@
            return recent && recent.view === view ? recent : __rustier_lookup_buffer(view);@
        }}@
        let __rustier_buffer_backing;@
        function __rustier_current_buffer() {{
            const memory = __rustier_exports.memory;@
            __rustier_buffer_backing ??= memory.toResizableBuffer?.();@
            return __rustier_buffer_backing ?? memory.buffer;@
        }}@
        function __rustier_attach_wasm_buffer(kind, count, address, capacityBytes, align) {{
            const type = __rustier_buffer_types_by_kind[kind];@
            const bytes = count * type.size;@
            const offset = {decode_address};@
            const view = new type.constructor(__rustier_current_buffer(), offset, count);@
            const previous = __rustier_recent_buffer;@
            if (previous) __rustier_register_buffer(previous.view, previous);@
            __rustier_recent_buffer = {{ view, address: {encode_address}, capacityBytes, align, bytes, kind }};@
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
            if (allocation === __rustier_recent_buffer) __rustier_recent_buffer = undefined;@
            else __rustier_unregister_buffer(buffer);@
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
        let inputs = function.inputs(db).iter().copied().enumerate();
        let arguments: Vec<_> = inputs
            .clone()
            .map(|(index, _)| format!("__rustier_handle_{index}"))
            .collect();
        let env = "__rustier_bridge::env()";
        let body = fragment(|p| render_body(env, &arguments, p));
        let params = comma_list(inputs.clone().filter(|(_, ty)| *ty != T::Void).map(
            |(index, ty)| {
                fragment(move |p| match ty {
                    T::I128 | T::U128 => {
                        frag!(__rustier_low_{index}: u64, ~__rustier_high_{index}: u64).apply(p)
                    }
                    T::JsValue | T::String => frag!(__rustier_raw_{index}: u32).apply(p),
                    _ => frag!(__rustier_raw_{index}: ~{ty.rust_name()}).apply(p),
                })
            },
        ));
        let conversions = fragment(|p| {
            for (index, kind) in inputs {
                let value = frag!(unsafe {
                    { __rustier_bridge::SysValue::borrow_raw(&__rustier_raw_ { index }) }
                });
                match kind {
                    T::String => frag!(let __rustier_handle_{index} = ~{value}.to_string().expect("Expected a JavaScript string");@).apply(p),
                    T::JsValue => frag!(let __rustier_handle_{index} = __rustier_bridge::borrow({value});@).apply(p),
                    T::Void => frag!(let __rustier_handle_{index} = ();@).apply(p),
                    T::I128 | T::U128 => {
                        let ty = kind.rust_name();
                        frag!(
                            let __rustier_handle_{index} = ({ty}::from(__rustier_high_{index}) << 64) | {ty}::from(__rustier_low_{index});@
                        ).apply(p);
                    }
                    _ => frag!(let __rustier_handle_{index} = __rustier_raw_{index};@).apply(p),
                }
            }
        });
        let kind = function.ret_type(db);
        let export = fragment(|p| {
            match kind {
                T::String => frag!(__rustier_bridge::SysValue::string({env}, &__rustier_output).into_raw()).apply(p),
                T::I128 | T::U128 => frag!(__rustier_bridge::SysValue::{kind.rust_name()}({env}, __rustier_output).into_raw()).apply(p),
                T::JsValue => frag!(__rustier_bridge::raw(__rustier_output)).apply(p),
                T::JsRef => frag!(__rustier_bridge::SysValue::from(__rustier_output).into_raw()).apply(p),
                T::Void => frag!(()).apply(p),
                _ => frag!(__rustier_output).apply(p),
            }
        });
        let ret = match kind {
            T::I128 | T::U128 | T::JsValue | T::JsRef | T::String => "u32",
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
            TransportTypeJs::Any if function.ret_type(db) == T::JsValue => {
                frag!(__rustier_values.get(result)).apply(p)
            }
            TransportTypeJs::Any
            | TransportTypeJs::String
            | TransportTypeJs::BigInt(BigIntType::I128 | BigIntType::U128) => {
                frag!(__rustier_values.__rustier_js_take(result)).apply(p)
            }
        });
        let args = function.inputs(db).iter().zip(arguments).enumerate();
        let call_arguments = comma_list(args.clone().filter(|&(_, (ty, _))| *ty != T::Void).map(
            |(index, (ty, argument))| {
                fragment(move |p| match ty {
                    T::I128 | T::U128 => frag!({argument}, ~{argument} >> {"64n"}).apply(p),
                    T::Usize if !self.mem64 => frag!(Number({ argument })).apply(p),
                    T::JsValue | T::String => frag!(handle_ { index }).apply(p),
                    _ => argument.apply(p),
                })
            },
        ));

        let check_error = function.can_return_error(db).then(|| {
            frag!(
                __rustier_values.__rustier_js_check_error();@
            )
        });
        let invoke = fragment(|p| {
            if function.ret_type(db) == T::Void {
                frag!(__rustier_call_void(__rustier_exports.{name}, {call_arguments});@).apply(p);
            } else {
                frag!(
                    let result;@
                    try {{
                        result = __rustier_exports.{name}({call_arguments});@
                    }} catch (error) {{
                        __rustier_values.__rustier_js_check_error();@
                        throw error;@
                    }}@
                )
                .apply(p);
            }
        });
        let call = frag!(
            {invoke}
            {check_error}
            {result_var} = {result};@
        );

        let handles = args.filter(|(_, (ty, _))| matches!(ty, T::JsValue | T::String));
        let inputs = fragment(|p| {
            for (index, (_, argument)) in handles.clone() {
                frag!(const handle_{index} = __rustier_values.__rustier_js_insert({argument});@try {"{\n"}).apply(p);
            }
        });
        let release = fragment(|p| {
            for (index, _) in handles.clone().rev() {
                frag!({"}"} finally {{ __rustier_values.__rustier_js_drop_ref(handle_{index});@ }}@).apply(p);
            }
        });
        frag!({{ {inputs}@{call}{release} }}).print()
    }
}
