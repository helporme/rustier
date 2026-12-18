use crate::{
    codegen::fragment::{FragmentOnce, comma_list, frag, fragment},
    ir::runtime::{Repr, Signature},
};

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
    fn flatten(&self, scalars: &mut Vec<&'static str>) -> Option<()> {
        match self {
            Self::Object(fields) => {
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
                if *len > 16 {
                    return None;
                }
                for _ in 0..*len {
                    item.flatten(scalars)?;
                }
            }
            Self::Scalar("()") => {}
            Self::Scalar("String" | "i128" | "u128" | "isize" | "usize")
            | Self::Option(_)
            | Self::Vec(_) => return None,
            Self::Scalar(ty) => scalars.push(ty),
        }
        (scalars.len() <= 16).then_some(())
    }

    pub fn contains_value(&self) -> bool {
        match self {
            Self::Scalar(ty) => *ty == "JsValue",
            Self::Object(fields) => fields.iter().any(|(_, field)| field.contains_value()),
            Self::Tuple(items) => items.iter().any(Self::contains_value),
            Self::Array(item, _) | Self::Vec(item) | Self::Option(item) => item.contains_value(),
        }
    }

    pub fn fixed_output(&self) -> bool {
        match self {
            Self::Scalar(ty) => !matches!(*ty, "String" | "JsValue"),
            Self::Object(fields) => fields.iter().all(|(_, field)| field.fixed_output()),
            Self::Tuple(items) => items.iter().all(Self::fixed_output),
            Self::Array(item, _) => item.fixed_output(),
            Self::Vec(_) | Self::Option(_) => false,
        }
    }

    fn rust_type(&self) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::Scalar("JsValue") => frag!(::rustier::JsValue).apply(p),
            Self::Scalar(ty) => ty.apply(p),
            Self::Array(item, len) => frag!([{ item.rust_type() }; { len }]).apply(p),
            Self::Tuple(fields) => {
                let types = comma_list(fields.iter().map(Self::rust_type));
                frag!(({ types },)).apply(p);
            }
            Self::Vec(item) => frag!(Vec<{ item.rust_type() }>).apply(p),
            Self::Option(item) => frag!(Option<{ item.rust_type() }>).apply(p),
            Self::Object(fields) => {
                let mut chunks = fields.chunks(16).peekable();
                let mut depth = 0;
                "::rustier::repr::Object<".apply(p);
                if fields.is_empty() {
                    "()".apply(p);
                }
                while let Some(chunk) = chunks.next() {
                    if chunks.peek().is_some() {
                        "::rustier::repr::More<".apply(p);
                        depth += 1;
                    }
                    let types = comma_list(chunk.iter().map(|(key, ty)| {
                        frag!(::rustier::repr::Field<{format!("{key:?}")}, {ty.rust_type()}>)
                    }));
                    frag!(({ types },)).apply(p);
                    if chunks.peek().is_some() {
                        ",".apply(p);
                    }
                }
                for _ in 0..=depth {
                    ">".apply(p);
                }
            }
        })
    }

    pub fn expanded(&self, index: &std::cell::Cell<usize>) -> impl FragmentOnce {
        fragment(move |p| match self {
            Self::Scalar("()") => "undefined".apply(p),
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
                let members = comma_list(
                    fields
                        .iter()
                        .map(|(key, ty)| frag!([{js_key(key)}]: {ty.expanded(index)})),
                );
                frag!({ { { members } } }).apply(p);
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
        fragment(move |p| match self {
            Self::Scalar("()") => frag!(__rustier_scalar.unit).apply(p),
            Self::Scalar(ty) => frag!(__rustier_scalar.{ty}).apply(p),
            Self::Array(item, len) => {
                frag!(__rustier_fixed({ len }, { item.javascript() })).apply(p)
            }
            Self::Tuple(items) => {
                let types = comma_list(items.iter().map(Self::javascript));
                frag!(__rustier_fixed({ items.len() }, null, [{ types }])).apply(p);
            }
            Self::Vec(item) => frag!(__rustier_list({ item.javascript() })).apply(p),
            Self::Option(item) => frag!(__rustier_optional({ item.javascript() })).apply(p),
            Self::Object(fields) => {
                let types = comma_list(fields.iter().map(|(_, ty)| ty.javascript()));
                let keys = fields.iter().map(|(key, _)| js_key(key));
                let members = comma_list(
                    keys.clone()
                        .enumerate()
                        .map(|(i, name)| frag!([{name}]: types[{i}].read(reader))),
                );
                let writes = fragment(move |p| {
                    for (i, name) in keys.enumerate() {
                        frag!(types[{i}].write(writer, __rustier_own(value, {name}, types[{i}].optional));@).apply(p);
                    }
                });

                frag!(
                    ((types) => ({{
                        read(reader) {{ return {{ {members} }}; }},@
                        write(writer, value) {{
                            if (value === null || typeof value !== "object") throw new TypeError("expected an object");@
                            {writes}
                        }}
                    }}))([{types}])
                ).apply(p);
            }
        })
    }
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
