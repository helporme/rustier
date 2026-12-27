use super::*;

pub(super) fn render_buffer_types(backend: &TransportBackend) -> impl FragmentOnce {
    let types = [
        ("i8", "Int8Array", "(x << 24 >> 24) !== x"),
        ("u8", "Uint8Array", "(x & 255) !== x"),
        ("i16", "Int16Array", "(x << 16 >> 16) !== x"),
        ("u16", "Uint16Array", "(x & 65535) !== x"),
        ("i32", "Int32Array", "(x | 0) !== x"),
        ("u32", "Uint32Array", "(x >>> 0) !== x"),
        ("i64", "BigInt64Array", "BigInt.asIntN(64, x) !== x"),
        ("u64", "BigUint64Array", "BigInt.asUintN(64, x) !== x"),
        ("f32", "Float32Array", ""),
        ("f64", "Float64Array", ""),
    ];

    let entries = comma_list(types.into_iter().enumerate().map(
        move |(kind, (name, ctor, check))| {
            let expected = match name {
                "i64" | "u64" => "bigint",
                _ => "number",
            };
            let store = move |index: &'static str| {
                let range = (!check.is_empty()).then(|| frag!(|| { check }));
                let overflow = (name == "f32").then(|| {
                    frag!(
                        if (Number.isFinite(x) && !Number.isFinite(Math.fround(x))) {{
                            throw new TypeError("number outside f32 range");@
                        }}@
                    )
                });

                let refresh = matches!(backend, TransportBackend::Wasm(_)).then(|| frag!(
                    if (__rustier_resizable_buffer === undefined && out.length === 0) {{
                        out = new this.constructor(__rustier_buffer_memory.buffer, offset, size);@
                    }}@
                ));
                frag!(
                    const x = input[start + {index}];@
                    if (typeof x !== {doubles(expected)} {range}) {{
                        throw new TypeError({doubles(frag!({"expected "}{name}))});@
                    }}@
                    {overflow}
                    {refresh}
                    out[{index}] = x;@
                )
            };
            let destination = match backend {
                TransportBackend::Node(_) => "out",
                TransportBackend::Wasm(_) => "offset, size",
            };
            let setup = fragment(move |p| match backend {
                TransportBackend::Node(_) => frag!(const size = out.length;@).apply(p),
                TransportBackend::Wasm(_) => frag!(
                    let out = new this.constructor(__rustier_current_buffer(), offset, size);@
                    if (__rustier_copy_typed(input, start, out, {doubles(ctor)}, this)) return;@
                )
                .apply(p),
            });

            let bulk = matches!(name, "i32" | "u32" | "i64" | "u64" | "f32" | "f64").then(|| {
                frag!(
                    for (; i + 3 < size; i += 4) {{
                        result[i] = view[i];@
                        result[i + 1] = view[i + 1];@
                        result[i + 2] = view[i + 2];@
                        result[i + 3] = view[i + 3];@
                    }}@
                )
            });

            frag!(
                [{doubles(name)}, {{
                    constructor: {ctor}, size: {ctor}.BYTES_PER_ELEMENT, kind: {kind},@
                    fromArray(input, start, {destination}) {{
                        {setup}
                        let i = 0;@
                        for (; i + 3 < size; i += 4) {{
                            {{ {store("i")} }}
                            {{ {store("i + 1")} }}
                            {{ {store("i + 2")} }}
                            {{ {store("i + 3")} }}
                        }}@
                        for (; i < size; i++) {{ {store("i")} }}@
                    }},@
                    toArray(view) {{
                        const size = view.length;@
                        switch (size) {{
                            case 0: return [];@
                            case 1: return [view[0]];@
                            case 2: return [view[0], view[1]];@
                            case 3: return [view[0], view[1], view[2]];@
                            case 4: return [view[0], view[1], view[2], view[3]];@
                        }}@
                        const result = new Array(size);@
                        Object.setPrototypeOf(result, null);@
                        let i = 0;@
                        {bulk}
                        for (; i < size; i++) result[i] = view[i];@
                        return Object.setPrototypeOf(result, Array.prototype);@
                    }}@
                }}]
            )
        },
    ));

    let accessors = matches!(backend, TransportBackend::Wasm(_)).then(|| frag!(
        const __rustier_array_getter = key => Function.call.bind(
            Object.getOwnPropertyDescriptor(Object.getPrototypeOf(Uint8Array.prototype), key).get
        );@
        const __rustier_array_kind = __rustier_array_getter(Symbol.toStringTag);@
        const __rustier_array_length_of = __rustier_array_getter("length");@
        const __rustier_array_buffer = __rustier_array_getter("buffer");@
        const __rustier_array_offset = __rustier_array_getter("byteOffset");@
        function __rustier_copy_typed(input, start, out, kind, type) {{
            if (!ArrayBuffer.isView(input) || __rustier_array_kind(input) !== kind) return false;@
            const length = __rustier_array_length_of(input);@
            if (start + out.length > length) return false;@
            const source = length === out.length ? input : new type.constructor(
                __rustier_array_buffer(input),
                __rustier_array_offset(input) + start * type.size, out.length
            );@
            out.set(source);@
            return true;@
        }}@
    ));
    frag!({accessors}const __rustier_buffer_types = new Map([{entries}]);@)
}
