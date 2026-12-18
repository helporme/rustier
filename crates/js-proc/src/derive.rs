use std::collections::{HashMap, HashSet};

use heck::{ToLowerCamelCase, ToSnakeCase};
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{
    Attribute, Data, DeriveInput, Error, Fields, Generics, LitStr, Member, Result, Type,
    ext::IdentExt, parse_quote, spanned::Spanned, visit::Visit,
};

fn attrs(list: &[Attribute], allowed: &[&str]) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    for attr in list.iter().filter(|attr| attr.path().is_ident("js")) {
        attr.parse_nested_meta(|meta| {
            let key = meta
                .path
                .get_ident()
                .map(ToString::to_string)
                .unwrap_or_default();
            if !allowed.contains(&key.as_str()) {
                return Err(meta.error("unsupported #[js] attribute at this location"));
            }
            let value = match key.as_str() {
                "case" | "tag" | "rename" => meta.value()?.parse::<LitStr>()?.value(),
                _ => String::new(),
            };
            if out.insert(key, value).is_some() {
                return Err(meta.error("duplicate #[js] attribute"));
            }
            Ok(())
        })?;
    }
    Ok(out)
}

enum Case {
    Original,
    Snake,
    Camel,
}

impl Case {
    fn name(&self, ident: &Ident, rename: Option<&String>) -> String {
        rename.cloned().unwrap_or_else(|| {
            let name = ident.unraw().to_string();
            match self {
                Case::Original => name,
                Case::Snake => name.to_snake_case(),
                Case::Camel => name.to_lower_camel_case(),
            }
        })
    }
}

enum Mode {
    Convert,
    Skip,
    Recursive,
}

struct Field<'a> {
    member: Member,
    key: String,
    binding: Ident,
    ty: &'a Type,
    mode: Mode,
}

struct Product<'a> {
    fields: Vec<Field<'a>>,
    positional: bool,
}

impl<'a> Product<'a> {
    fn parse(fields: &'a Fields, case: &Case, reserved: Option<&str>) -> Result<Self> {
        let positional = matches!(fields, Fields::Unnamed(_));
        let mut names = HashSet::new();
        if !positional {
            names.extend(reserved.map(str::to_owned));
        }
        if positional && reserved == Some("values") {
            return Err(Error::new(
                fields.span(),
                "tuple variant payload collides with tag `values`",
            ));
        }
        let mut layout = Vec::new();
        let mut index = 0;
        for (i, field) in fields.iter().enumerate() {
            let attrs = attrs(&field.attrs, &["skip", "rename"])?;
            let mode = if attrs.contains_key("skip") {
                Mode::Skip
            } else {
                Mode::Convert
            };
            let (member, key) = if let Some(id) = &field.ident {
                (
                    Member::Named(id.clone()),
                    case.name(id, attrs.get("rename")),
                )
            } else {
                if attrs.contains_key("rename") {
                    return Err(Error::new(field.span(), "cannot rename a positional field"));
                }
                (Member::Unnamed(i.into()), index.to_string())
            };
            if !matches!(mode, Mode::Skip) {
                if !names.insert(key.clone()) {
                    return Err(Error::new(
                        field.span(),
                        format!("duplicate JS field `{key}`"),
                    ));
                }
                index += 1;
            }
            layout.push(Field {
                member,
                key,
                binding: format_ident!("__field_{i}"),
                ty: &field.ty,
                mode,
            });
        }
        Ok(Self {
            fields: layout,
            positional,
        })
    }

    fn add_bounds(&mut self, name: &Ident, generics: &mut Generics, rt: &TokenStream) {
        for Field { ty, mode, .. } in &mut self.fields {
            let bound = match mode {
                Mode::Skip => quote!(::core::default::Default),
                _ => quote!(#rt::Js),
            };
            if matches!(mode, Mode::Convert) {
                let mut refs = FieldTypes {
                    container: name,
                    recursive: false,
                    params: generics.type_params().map(|p| &p.ident).collect(),
                    used: Vec::new(),
                };
                refs.visit_type(ty);
                if refs.recursive {
                    *mode = Mode::Recursive;
                    let used = refs.used;
                    generics
                        .make_where_clause()
                        .predicates
                        .push(parse_quote!(#ty: 'static));
                    for param in used {
                        generics
                            .make_where_clause()
                            .predicates
                            .push(parse_quote!(#param: #bound));
                    }
                    continue;
                }
            }
            if !generics.params.is_empty() {
                generics
                    .make_where_clause()
                    .predicates
                    .push(parse_quote!(#ty: #bound));
            }
        }
    }

    fn representation(&self, rt: &TokenStream) -> TokenStream {
        let fields: Vec<_> = self
            .fields
            .iter()
            .filter_map(|Field { ty, mode, key, .. }| {
                let repr = match mode {
                    Mode::Skip => return None,
                    Mode::Recursive => quote!(#rt::repr::Handle),
                    Mode::Convert => quote!(<#ty as #rt::Js>::Repr),
                };
                Some(quote!(#rt::repr::Field<#key, #repr>))
            })
            .collect();
        let mut chunks = fields.chunks(16).rev();
        let last = chunks.next().unwrap_or_default();
        let ty = chunks.fold(
            quote!((#(#last,)*)),
            |tail, fields| quote!(#rt::repr::More<(#(#fields,)*), #tail>),
        );
        let wrapper = if self.positional {
            quote!(#rt::repr::Positional)
        } else {
            quote!(#rt::repr::Object)
        };
        quote!(#wrapper<#ty>)
    }

    fn size(&self, rt: &TokenStream) -> TokenStream {
        let sizes = self.fields.iter().filter_map(
            |Field {
                 mode, member, ty, ..
             }| match mode {
                Mode::Skip => None,
                Mode::Recursive => Some(quote!(4usize)),
                Mode::Convert => Some(quote!(<#ty as #rt::Js>::byte_size(&self.#member)?)),
            },
        );
        quote! {
            if let Some(size) = <Self::Repr as #rt::Repr>::BYTE_SIZE { return Ok(size); }
            let mut size = 0usize;
            #(size = #rt::__private::add(size, #sizes)?;)*
            Ok(size)
        }
    }

    fn write(&self) -> TokenStream {
        let fields = self
            .fields
            .iter()
            .filter(|field| !matches!(field.mode, Mode::Skip))
            .map(|Field { key, binding, .. }| quote!(out.field(#key, #binding)?;));
        let start = if self.positional {
            quote!(out.array()?;)
        } else {
            quote!(out.object()?;)
        };
        quote!(#start #(#fields)*)
    }

    fn pattern(&self, ctor: &TokenStream) -> TokenStream {
        let fields = self.fields.iter().map(
            |Field {
                 member,
                 binding,
                 mode,
                 ..
             }| match mode {
                Mode::Skip => quote!(#member: _),
                _ => quote!(#member: #binding),
            },
        );
        quote!(#ctor { #(#fields),* })
    }

    fn read(&self, ctor: &TokenStream) -> TokenStream {
        let len = self
            .fields
            .iter()
            .filter(|f| !matches!(f.mode, Mode::Skip))
            .count();
        let check = if self.positional {
            quote!(input.array(#len)?;)
        } else {
            quote!(input.object()?;)
        };
        let fields = self.fields.iter().map(
            |Field {
                 member,
                 key,
                 ty,
                 mode,
                 ..
             }| {
                let expr = match mode {
                    Mode::Skip => quote!(::core::default::Default::default()),
                    _ => quote!(input.field::<#ty>(#key)?),
                };
                quote!(#member: #expr)
            },
        );
        quote!(#check Ok(#ctor { #(#fields),* }))
    }
}

struct FieldTypes<'a> {
    container: &'a Ident,
    recursive: bool,
    params: HashSet<&'a Ident>,
    used: Vec<Ident>,
}

impl<'ast> Visit<'ast> for FieldTypes<'_> {
    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        let last = &ty.path.segments.last().unwrap().ident;
        if last == "Self" || last == self.container {
            self.recursive = true;
            return;
        }
        let first = &ty.path.segments.first().unwrap().ident;
        if self.params.contains(first) {
            self.used.push(first.clone());
        }
        syn::visit::visit_type_path(self, ty)
    }
}

pub fn expand(input: DeriveInput) -> Result<TokenStream> {
    let rt = match crate_name("rustier") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let id = format_ident!("{name}");
            quote!(::#id)
        }
        // rust-analyzer's proc-macro server may not have a Cargo manifest.
        Err(_) => quote!(::rustier),
    };
    let options = attrs(
        &input.attrs,
        if matches!(input.data, Data::Enum(_)) {
            &["case", "tag"]
        } else {
            &["case"]
        },
    )?;
    let case = match options.get("case").map(String::as_str) {
        None => Case::Original,
        Some("snake_case") => Case::Snake,
        Some("camelCase") => Case::Camel,
        _ => {
            return Err(Error::new(
                input.ident.span(),
                "expected `snake_case` or `camelCase`",
            ));
        }
    };
    let mut generics = input.generics;
    let ident = input.ident;
    let (repr, size, write, read) = match input.data {
        Data::Union(_) => {
            return Err(Error::new(
                ident.span(),
                "JS conversion requires a struct or enum",
            ));
        }
        Data::Struct(data) => {
            let mut product = Product::parse(&data.fields, &case, None)?;
            product.add_bounds(&ident, &mut generics, &rt);
            let pattern = product.pattern(&quote!(Self));
            let write = product.write();
            (
                product.representation(&rt),
                product.size(&rt),
                quote!(let #pattern = self; #write Ok(())),
                product.read(&quote!(Self)),
            )
        }
        Data::Enum(data) => {
            let tagged = data
                .variants
                .iter()
                .any(|v| !matches!(v.fields, Fields::Unit));
            let tag = options.get("tag").map(String::as_str).unwrap_or("type");
            let mut names = HashSet::new();
            let mut writes = Vec::new();
            let mut sizes = Vec::new();
            let mut reads = Vec::new();
            let mut repr = quote!(#rt::repr::End);
            for v in data.variants.iter().rev() {
                let name = case.name(&v.ident, attrs(&v.attrs, &["rename"])?.get("rename"));
                if !names.insert(name.clone()) {
                    return Err(Error::new(
                        v.ident.span(),
                        format!("duplicate JS variant `{name}`"),
                    ));
                }
                let variant = &v.ident;
                let ctor = quote!(Self::#variant);
                if !tagged {
                    writes.push(quote!(#ctor => out.write_str(#name)));
                    sizes.push(quote!(#ctor => Ok(4 + #name.len())));
                    reads.push(quote!(#name => Ok(#ctor)));
                    continue;
                }
                let mut product = Product::parse(&v.fields, &case, Some(tag))?;
                product.add_bounds(&ident, &mut generics, &rt);
                let pat = product.pattern(&ctor);
                let ty = product.representation(&rt);
                repr = quote!(#rt::repr::Variant<#name, #ty, #repr>);
                let fields = product.write();
                let body = if product.positional {
                    quote!(out.object()?; out.payload(|out| { #fields Ok(()) })?;)
                } else {
                    fields
                };
                writes.push(quote!(#pat => { #body out.tag(#tag, #name) }));
                let payload = product
                    .positional
                    .then(|| quote!(let input = &mut input.payload()?;));
                let construct = product.read(&ctor);
                reads.push(quote!(#name => { #payload #construct }));
            }
            let source = if tagged {
                quote!(input.field::<::std::string::String>(#tag)?)
            } else {
                quote!(<::std::string::String as #rt::Js>::decode(input)?)
            };
            let read = quote!(match #source.as_str() {
                #(#reads,)*
                unknown => Err(#rt::JsError::new(format!("unknown {} variant `{unknown}`", stringify!(#ident)))),
            });
            let write = quote!(match self { #(#writes,)* });
            if tagged {
                (
                    quote!(#rt::repr::Tagged<#tag, #repr>),
                    quote!(Ok(4)),
                    write,
                    read,
                )
            } else {
                (
                    quote!(::std::string::String),
                    quote!(match <Self::Repr as #rt::Repr>::BYTE_SIZE {
                        Some(size) => Ok(size),
                        None => match self { #(#sizes,)* },
                    }),
                    write,
                    read,
                )
            }
        }
    };
    let (imp, args, where_) = generics.split_for_impl();
    Ok(quote! {
        unsafe impl #imp #rt::Js for #ident #args #where_ {
            type Repr = #repr;

            fn byte_size(&self) -> ::core::result::Result<usize, #rt::JsError> {
                #size
            }

            fn encode(self, out: &mut #rt::Encoder) -> ::core::result::Result<(), #rt::JsError> {
                #write
            }

            fn decode(input: &mut #rt::Decoder) -> ::core::result::Result<Self, #rt::JsError> {
                #read
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_ambiguous_wire_shapes_in_either_direction() {
        for source in [
            r#"struct S { a: u8, #[js(rename = "a")] b: u8 }"#,
            r#"enum E { A { #[js(rename = "type")] name: String } }"#,
            r#"#[js(tag = "values")] enum E { A(u8) }"#,
            r#"enum E { A, #[js(rename = "A")] B }"#,
            r#"struct S(#[js(opaque)] u8);"#,
            r#"struct S(#[js(handle)] u8);"#,
        ] {
            assert!(expand(syn::parse_str(source).unwrap()).is_err(), "{source}");
        }
    }
}
