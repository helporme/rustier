use crate::{
    codegen::fragment::{FragmentOnce, comma_list, curlies, frag, fragment},
    ir::runtime::{Repr, Signature},
};
use rustier_js_syntax::JsOutput;

const MAX_FLAT_ARGS: usize = 32;

impl Signature {
    pub fn rust_type(&self) -> impl FragmentOnce {
        fragment(move |p| {
            "(".apply(p);
            for input in &self.inputs {
                frag!({"("}{input.rust_type()},).apply(p);
            }
            "()".apply(p);
            for _ in &self.inputs {
                ")".apply(p);
            }
            frag!(, {self.output.rust_type()}{")"}).apply(p);
        })
    }

    pub fn flattened(&self) -> Option<Vec<&'static str>> {
        let mut scalars = Vec::new();
        for input in &self.inputs {
            input.flatten(&mut scalars)?;
        }
        Some(scalars)
    }
}

impl Repr {
    pub fn wasm_result(&self, mode: JsOutput) -> Option<&'static str> {
        match self {
            _ if mode == JsOutput::Discard => Some("u32"),
            Self::UnitEnum(..) => Some("u32"),
            Self::Scalar("bool") => Some("u8"),
            Self::Scalar(
                ty @ ("i8" | "u8" | "i16" | "u16" | "i32" | "u32" | "f32" | "f64" | "i64" | "u64"),
            ) => Some(ty),
            _ => None,
        }
    }

    fn flatten(&self, scalars: &mut Vec<&'static str>) -> Option<()> {
        match self {
            Self::UnitEnum(..) | Self::Scalar("JsValue" | "char") => scalars.push("u32"),
            Self::Scalar("bool") => scalars.push("u8"),
            Self::Object(fields) | Self::Positional(fields) => {
                for (_, field) in fields {
                    field.flatten(scalars)?;
                }
            }
            Self::Tuple(fields) => {
                for field in fields {
                    field.flatten(scalars)?;
                }
            }
            Self::Array(item, len) => {
                if *len > MAX_FLAT_ARGS {
                    return None;
                }
                for _ in 0..*len {
                    item.flatten(scalars)?;
                }
            }
            Self::Scalar("()") => {}
            Self::Scalar("String") => scalars.extend(["usize", "u32"]),
            Self::Scalar("i128" | "u128") => scalars.extend(["u64", "u64"]),
            Self::Scalar("isize" | "usize" | "Self")
            | Self::Option(_)
            | Self::Vec(_)
            | Self::Set(_)
            | Self::Map(..)
            | Self::Tagged(..) => return None,
            Self::Scalar(ty) => scalars.push(ty),
        }
        (scalars.len() <= MAX_FLAT_ARGS).then_some(())
    }

    pub fn contains_value(&self) -> bool {
        self.contains_scalar("JsValue")
    }

    pub(in crate::codegen) fn contains_scalar(&self, name: &str) -> bool {
        match self {
            Self::Scalar(ty) => *ty == name,
            Self::UnitEnum(..) => false,
            Self::Object(fields) | Self::Positional(fields) | Self::Tagged(_, fields) => {
                fields.iter().any(|(_, field)| field.contains_scalar(name))
            }
            Self::Tuple(items) => items.iter().any(|item| item.contains_scalar(name)),
            Self::Array(item, _) | Self::Vec(item) | Self::Option(item) | Self::Set(item) => {
                item.contains_scalar(name)
            }
            Self::Map(key, value) => key.contains_scalar(name) || value.contains_scalar(name),
        }
    }

    pub fn fixed_output(&self) -> bool {
        match self {
            Self::UnitEnum(..) => true,
            Self::Scalar(ty) => !matches!(*ty, "String" | "JsValue" | "Self"),
            Self::Object(fields) | Self::Positional(fields) => {
                fields.iter().all(|(_, field)| field.fixed_output())
            }
            Self::Tuple(items) => items.iter().all(Self::fixed_output),
            Self::Array(item, _) => item.fixed_output(),
            Self::Vec(_) | Self::Option(_) | Self::Set(_) | Self::Map(..) | Self::Tagged(..) => {
                false
            }
        }
    }

    fn rust_type(&self) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::Scalar("JsValue") => frag!(::rustier::JsRef).apply(p),
            Self::Scalar("Self") => frag!(::rustier::repr::BackRef).apply(p),
            Self::Scalar(ty) => ty.apply(p),
            Self::Array(item, len) => frag!([{ item.rust_type() }; { len }]).apply(p),
            Self::Tuple(fields) => {
                let types = comma_list(fields.iter().map(Self::rust_type));
                frag!(({ types },)).apply(p);
            }
            Self::Vec(item) => frag!(Vec<{ item.rust_type() }>).apply(p),
            Self::Option(item) => frag!(Option<{ item.rust_type() }>).apply(p),
            Self::Set(item) => frag!(::rustier::repr::Set<{ item.rust_type() }>).apply(p),
            Self::Map(key, value) => {
                frag!(::rustier::repr::Map<{key.rust_type()}, {value.rust_type()}>).apply(p);
            }
            Self::UnitEnum(name, variants) => {
                let cases = variants.iter().map(|name| (name, &Self::Scalar("()")));
                variant_type("UnitEnum", name, cases).apply(p);
            }
            Self::Tagged(tag, variants) => {
                let cases = variants.iter().map(|(name, fields)| (name, fields));
                variant_type("Tagged", tag, cases).apply(p);
            }
            Self::Object(fields) | Self::Positional(fields) => {
                let wrapper = if matches!(self, Self::Positional(_)) {
                    "Positional"
                } else {
                    "Object"
                };
                frag!(::rustier::repr::{wrapper}<{field_types(fields)}>).apply(p);
            }
        })
    }

    pub fn expanded(&self, index: &std::cell::Cell<usize>) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::UnitEnum(_, variants) => {
                let i = index.get();
                index.set(i + 1);
                let names = comma_list(variants.iter().map(|name| js_key(name)));
                frag!([{ names }][a_ { i }]).apply(p);
            }
            Self::Scalar("()") => "undefined".apply(p),
            Self::Scalar("String") => {
                let i = index.get();
                index.set(i + 2);
                frag!(__rustier_values.stringFromMemory(a_{i}, a_{i + 1})).apply(p);
            }
            Self::Scalar(ty @ ("i128" | "u128")) => {
                let i = index.get();
                index.set(i + 2);
                let high = fragment(move |p| {
                    if *ty == "u128" {
                        frag!(BigInt.asUintN(64, a_{i + 1})).apply(p);
                    } else {
                        frag!(a_{i + 1}).apply(p);
                    }
                });
                frag!((({ high } << { "64n" }) | BigInt.asUintN(64, a_ { i }))).apply(p);
            }
            Self::Scalar(ty) => {
                let i = index.get();
                index.set(i + 1);
                match *ty {
                    "JsValue" => frag!(__rustier_values.get(a_ { i })).apply(p),
                    "bool" => frag!(a_{i} !== 0).apply(p),
                    "u32" => frag!(a_{i} >>> 0).apply(p),
                    "u64" => frag!(BigInt.asUintN(64, a_ { i })).apply(p),
                    "char" => frag!(String.fromCodePoint(a_ { i })).apply(p),
                    _ => frag!(a_ { i }).apply(p),
                }
            }
            Self::Object(fields) => {
                object_literal(fields, None, |_, ty| ty.expanded(index)).apply(p);
            }
            Self::Positional(fields) => {
                let values = comma_list(fields.iter().map(|(_, ty)| ty.expanded(index)));
                frag!([{ values }]).apply(p);
            }
            Self::Tuple(items) => {
                let values = comma_list(items.iter().map(|item| item.expanded(index)));
                frag!([{ values }]).apply(p);
            }
            Self::Array(item, len) => {
                let values = comma_list((0..*len).map(|_| item.expanded(index)));
                frag!([{ values }]).apply(p);
            }
            _ => unreachable!(),
        })
    }

    pub fn javascript(&self) -> impl FragmentOnce {
        fragment(move |p| {
            if !self.contains_scalar("Self") {
                self.codec(None, None).apply(p);
                return;
            }

            match self {
                Self::Vec(item) => frag!(__rustier_list({item.javascript()}, __rustier_checked_length)).apply(p),
                Self::Option(item) => frag!(__rustier_optional({item.javascript()})).apply(p),
                _ => frag!(__rustier_recursive(__rustier_self => {self.codec(None, Some("__rustier_self"))})).apply(p),
            }
        })
    }

    fn codec<'a>(
        &'a self,
        tag: Option<&'a str>,
        recursive: Option<&'static str>,
    ) -> impl FragmentOnce {
        let length = recursive.map(|_| frag!(, __rustier_checked_length));
        fragment(move |p| match self {
            Self::Scalar("()") => frag!(__rustier_scalar.unit).apply(p),
            Self::Scalar("Self") => recursive.unwrap().apply(p),
            Self::Scalar(ty @ ("f32" | "char")) if recursive.is_some() => {
                frag!(__rustier_recursive_scalar.{ty}).apply(p);
            }
            Self::Scalar(ty) => frag!(__rustier_scalar.{ty}).apply(p),
            Self::Array(item, _) | Self::Vec(item) => {
                if let Self::Vec(_) = self
                    && recursive.is_none()
                    && let Self::Object(fields) = item.as_ref()
                    && let Some(codec) = numeric_record_list(fields)
                {
                    codec.apply(p);
                    return;
                }
                let context = recursive.filter(|_| **item != Self::Scalar("f32"));
                let item = item.codec(None, context);
                if let Self::Array(_, len) = self {
                    frag!(__rustier_fixed({ len }, { item }, null { length })).apply(p);
                } else {
                    frag!(__rustier_list({item}{length})).apply(p);
                }
            }
            Self::Tuple(items) => {
                let types = comma_list(items.iter().map(|ty| ty.codec(None, recursive)));
                frag!(__rustier_fixed({items.len()}, null, [{types}]{length})).apply(p);
            }
            Self::Set(item) => frag!(__rustier_set({ item.javascript() })).apply(p),
            Self::Map(key, value) => {
                frag!(__rustier_map({ key.javascript() }, { value.javascript() })).apply(p);
            }
            Self::UnitEnum(name, variants) => {
                let names = comma_list(variants.iter().map(|name| js_key(name)));
                frag!(__rustier_unit_enum({ js_key(name) }, [{ names }])).apply(p);
            }
            Self::Tagged(tag, variants) => {
                let entries = comma_list(variants.iter().map(|(name, fields)| {
                    frag!([{ js_key(name) }, { fields.codec(Some(tag), recursive) }])
                }));
                let unknown = recursive.map(|_| frag!(, __rustier_unknown_variant));
                frag!(__rustier_tagged({js_key(tag)}, [{entries}]{unknown})).apply(p);
            }
            Self::Option(item) => {
                frag!(__rustier_optional({ item.codec(None, recursive) })).apply(p)
            }
            Self::Object(fields) | Self::Positional(fields) => {
                let positional = matches!(self, Self::Positional(_));
                let types = comma_list(fields.iter().map(|(_, ty)| ty.codec(None, recursive)));
                let read = fragment(|p| {
                    if positional {
                        let values =
                            comma_list((0..fields.len()).map(|i| frag!(types[{ i }].read(reader))));
                        frag!(positional: true, read(reader) {{ return [{values}]; }}).apply(p);
                    } else {
                        let object =
                            object_literal(fields, tag, |i, _| frag!(types[{ i }].read(reader)));
                        if tag.is_some() {
                            frag!(readTagged(reader, name) {{ return ~{object}; }}).apply(p);
                        } else {
                            frag!(read(reader) {{ return ~{object}; }}).apply(p);
                        }
                    }
                });
                let writes = fragment(move |p| {
                    if positional {
                        frag!(__rustier_array_length(value, {fields.len()}{length});@).apply(p);
                    } else {
                        frag!(
                            if (value === null || typeof value !== "object") throw new TypeError("expected an object");@
                            const descriptor = __rustier_needs_descriptor(value);@
                        ).apply(p);
                    }
                    for (i, (key, ty)) in fields.iter().enumerate() {
                        let optional = matches!(ty, Self::Option(_)).then(|| frag!(, true));
                        let key = js_key(key);
                        let direct = (!positional).then(|| {
                            frag!(
                                !descriptor && __rustier_has_own(value, {&key}) ? value[{&key}] :
                            )
                        });
                        frag!(types[{i}].write(writer, {direct} __rustier_own(value, {&key}{optional}));@).apply(p);
                    }
                });

                frag!(
                    ((types) => ({{
                        {read},@
                        write(writer, value) {{ {writes} }}
                    }}))([{types}])
                )
                .apply(p);
            }
        })
    }
}

pub(super) fn number_layout(ty: &str) -> Option<(&'static str, usize)> {
    Some(match ty {
        "i8" => ("Int8", 1),
        "u8" => ("Uint8", 1),
        "i16" => ("Int16", 2),
        "u16" => ("Uint16", 2),
        "i32" => ("Int32", 4),
        "u32" => ("Uint32", 4),
        "f32" => ("Float32", 4),
        "f64" => ("Float64", 8),
        _ => return None,
    })
}

fn numeric_record_list(fields: &[(String, Repr)]) -> Option<impl FragmentOnce> {
    if fields.is_empty() || fields.len() > MAX_FLAT_ARGS {
        return None;
    }

    let mut stride = 0;
    let mut layout = Vec::with_capacity(fields.len());
    for (_, field) in fields {
        let Repr::Scalar(ty) = field else { return None };
        let (kind, bytes) = number_layout(ty)?;
        layout.push((*ty, kind, stride));
        stride += bytes;
    }

    Some(fragment(move |p| {
        let object = object_literal(fields, None, |i, _| {
            let (_, kind, offset) = layout[i];
            frag!(view.get{kind}(base + {offset}, true))
        });
        let writes = fragment(|p| {
            for ((key, _), &(ty, kind, offset)) in fields.iter().zip(&layout) {
                let key = js_key(key);
                frag!(
                    view.set{kind}(base + {offset}, __rustier_scalar.{ty}.convert(
                        !descriptor && __rustier_has_own(value, {&key})
                            ? value[{&key}] : __rustier_own(value, {&key})
                    ), true);@
                )
                .apply(p);
            }
        });

        frag!(
            __rustier_record_list({stride}, (view, base) => ({object}), (view, base, value) => {{
                if (value === null || typeof value !== "object") throw new TypeError("expected an object");@
                const descriptor = __rustier_needs_descriptor(value);@
                {writes}
            }})
        ).apply(p);
    }))
}

fn object_literal<'a, F: FragmentOnce>(
    fields: &'a [(String, Repr)],
    tag: Option<&'a str>,
    value: impl Fn(usize, &'a Repr) -> F,
) -> impl FragmentOnce {
    let members = comma_list(fields.iter().enumerate().map(move |(i, (key, ty))| {
        let name = if key == "__proto__" {
            "[\"__proto__\"]".into()
        } else {
            js_key(key)
        };
        frag!({name}: {value(i, ty)})
    }));
    let tag = tag.map(|tag| {
        let separator = (!fields.is_empty()).then_some(",");
        frag!({separator}[{js_key(tag)}]: name)
    });
    curlies((members, tag))
}

fn field_types(fields: &[(String, Repr)]) -> impl FragmentOnce {
    fragment(move |p| {
        let (chunk, rest) = fields.split_at(fields.len().min(16));
        let types = comma_list(chunk.iter().map(
            |(key, ty)| frag!(::rustier::repr::Field<{format!("{key:?}")}, {ty.rust_type()}>),
        ));
        match (chunk, rest) {
            ([], _) => frag!(()).apply(p),
            (_, []) => frag!(({ types },)).apply(p),
            _ => frag!(::rustier::repr::More<({types},), {field_types(rest)}>).apply(p),
        }
    })
}

fn variant_type<'a>(
    wrapper: &'static str,
    tag: &'a str,
    cases: impl ExactSizeIterator<Item = (&'a String, &'a Repr)>,
) -> impl FragmentOnce {
    fragment(move |p| {
        let count = cases.len();
        frag!(::rustier::repr::{wrapper} < { format!("{tag:?}") },).apply(p);
        for (name, fields) in cases {
            frag!(::rustier::repr::Variant < { format!("{name:?}") }, {
                fields.rust_type()
            },)
            .apply(p);
        }

        "::rustier::repr::End".apply(p);
        for _ in 0..=count {
            ">".apply(p);
        }
    })
}

fn js_key(key: &str) -> String {
    let mut literal = String::from("\"");
    for ch in key.chars() {
        match ch {
            '"' => literal.push_str("\\\""),
            '\\' => literal.push_str("\\\\"),
            ' '..='~' => literal.push(ch),
            _ => literal.extend(ch.escape_unicode()),
        }
    }
    literal.push('"');
    literal
}
