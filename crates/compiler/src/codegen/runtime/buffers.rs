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
            let read = move || {
                let range = (!check.is_empty()).then(|| frag!(|| { check }));
                let overflow = (name == "f32").then(|| {
                    frag!(
                        if (Number.isFinite(x) && !Number.isFinite(Math.fround(x))) {{
                            throw new TypeError("number outside f32 range");@
                        }}@
                    )
                });

                frag!(
                    const x = input[start + i];@
                    if (typeof x !== {doubles(expected)} {range}) {{
                        throw new TypeError({doubles(frag!({"expected "}{name}))});@
                    }}@
                    {overflow}
                )
            };
            let destination = match backend {
                TransportBackend::Node(_) => "out",
                TransportBackend::Wasm(_) => "offset, size",
            };
            let common_read = read();
            let setup = fragment(move |p| match backend {
                TransportBackend::Node(_) => frag!(const size = out.length;@).apply(p),
                TransportBackend::Wasm(_) => frag!(
                    let out = new this.constructor(__rustier_current_buffer(), offset, size);@
                    if (__rustier_resizable_buffer === undefined) {{
                        for (let i = 0; i < size; i++) {{
                            {read()}
                            if (out.length === 0) {{
                                out = new this.constructor(__rustier_buffer_memory.buffer, offset, size);@
                            }}@
                            out[i] = x;@
                        }}@
                        return;@
                    }}@
                ).apply(p),
            });

            frag!(
                [{doubles(name)}, {{
                    constructor: {ctor}, size: {ctor}.BYTES_PER_ELEMENT, kind: {kind},@
                    fromArray(input, start, {destination}) {{
                        {setup}
                        for (let i = 0; i < size; i++) {{
                            {common_read}
                            out[i] = x;@
                        }}@
                    }},@
                    toArray(view) {{
                        const size = view.length;@
                        const result = new Array(size);@
                        Object.setPrototypeOf(result, null);@
                        for (let i = 0; i < size; i++) result[i] = view[i];@
                        return Object.setPrototypeOf(result, Array.prototype);@
                    }}@
                }}]
            )
        },
    ));

    frag!(const __rustier_buffer_types = new Map([{entries}]);@)
}
