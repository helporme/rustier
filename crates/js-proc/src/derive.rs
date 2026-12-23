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
        let generic = !generics.params.is_empty();
        let mut refs = FieldTypes {
            container: name,
            params: generics.type_params().map(|p| p.ident.clone()).collect(),
            recursive: false,
            used: Vec::new(),
        };
        let bounds = &mut generics.make_where_clause().predicates;
        for Field { ty, mode, .. } in &mut self.fields {
            if matches!(mode, Mode::Skip) {
                if generic {
                    bounds.push(parse_quote!(#ty: ::core::default::Default));
                }
                continue;
            }

            refs.recursive = false;
            refs.used.clear();
            refs.visit_type(ty);
            if refs.recursive {
                *mode = Mode::Recursive;
                bounds.push(parse_quote!(#ty: 'static));
                for param in &refs.used {
                    bounds.push(parse_quote!(#param: #rt::Js));
                }
            } else if generic {
                bounds.push(parse_quote!(#ty: #rt::Js));
            }
        }
    }

    fn included(&self) -> impl Iterator<Item = &Field<'a>> {
        self.fields.iter().filter(|f| !matches!(f.mode, Mode::Skip))
    }

    fn representation(
        &self,
        rt: &TokenStream,
        mut recursive: Option<&mut Recursion>,
    ) -> TokenStream {
        let fields: Vec<_> = self
            .fields
            .iter()
            .filter_map(|Field { ty, mode, key, .. }| {
                let repr = match (&mut recursive, mode) {
                    (Some(plan), _) => plan.field(ty, mode, rt)?,
                    (None, Mode::Skip) => return None,
                    (None, Mode::Recursive) => quote!(#rt::repr::Handle),
                    (None, Mode::Convert) => quote!(<#ty as #rt::Js>::Repr),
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

    fn layout(&self, rt: &TokenStream) -> Option<TokenStream> {
        if self.fields.is_empty() || self.fields.iter().any(|f| !matches!(f.mode, Mode::Convert)) {
            return None;
        }

        let checks = self.fields.iter().map(|Field { member, ty, .. }| {
            quote! {
                let valid = valid
                    && <<#ty as #rt::Js>::Layout as #rt::convert::Layout<#ty>>::COMPATIBLE
                    && ::core::mem::offset_of!(Self, #member) == offset;
                let offset = offset + ::core::mem::size_of::<#ty>();
            }
        });
        Some(quote! {
            const COMPATIBLE: bool = {
                let valid = !::core::mem::needs_drop::<Self>();
                let offset = 0usize;
                #(#checks)*
                valid && offset == ::core::mem::size_of::<Self>()
            };
        })
    }

    fn size(&self, rt: &TokenStream, initial: TokenStream) -> TokenStream {
        let sizes = self.included().map(|field| {
            let Field { binding, ty, .. } = field;
            if matches!(field.mode, Mode::Recursive) {
                quote!(4usize)
            } else {
                quote!(<#ty as #rt::Js>::byte_size(#binding)?)
            }
        });
        quote! {
            let size = #initial;
            #(let size = size.checked_add(#sizes)
                .ok_or_else(|| #rt::JsError::new("value too large"))?;)*
            Ok(size)
        }
    }

    fn write(&self) -> TokenStream {
        let fields = self
            .included()
            .map(|Field { key, binding, .. }| quote!(out.field(#key, #binding)?;));
        let start = if self.positional {
            quote!(out.array()?;)
        } else {
            quote!(out.object()?;)
        };
        quote!(#start #(#fields)*)
    }

    fn pattern(&self, ctor: &TokenStream) -> TokenStream {
        let fields = self.included().map(|field| {
            let Field {
                member, binding, ..
            } = field;
            quote!(#member: #binding)
        });
        quote!(#ctor { #(#fields,)* .. })
    }

    fn read(&self, ctor: &TokenStream) -> TokenStream {
        let check = if self.positional {
            let len = self.included().count();
            quote!(input.array(#len)?;)
        } else {
            quote!(input.object()?;)
        };
        let fields = self.fields.iter().map(|field| {
            let Field {
                member, key, ty, ..
            } = field;
            match field.mode {
                Mode::Skip => quote!(#member: ::core::default::Default::default()),
                _ => quote!(#member: input.field::<#ty>(#key)?),
            }
        });
        quote!(#check Ok(#ctor { #(#fields),* }))
    }
}

#[derive(Default)]
struct Recursion {
    found: bool,
    unsupported: bool,
    checks: Vec<TokenStream>,
    bounds: Vec<TokenStream>,
}

impl Recursion {
    fn field(&mut self, ty: &Type, mode: &Mode, rt: &TokenStream) -> Option<TokenStream> {
        let (expected, shape) = match mode {
            Mode::Skip => {
                self.unsupported = true;
                return None;
            }
            Mode::Recursive => {
                self.found = true;
                let Some(link) = Self::link(ty, rt) else {
                    self.unsupported = true;
                    return None;
                };
                link
            }
            Mode::Convert => {
                self.bounds.push(quote!(#ty));
                let repr = quote!(<#ty as #rt::Js>::Repr);
                (repr.clone(), repr)
            }
        };
        self.checks.push(quote!(
            ::core::any::TypeId::of::<#ty>() == ::core::any::TypeId::of::<#expected>()
        ));
        Some(shape)
    }

    fn link(ty: &Type, rt: &TokenStream) -> Option<(TokenStream, TokenStream)> {
        let Type::Path(path) = ty else { return None };
        let segment = path.path.segments.last()?;
        let wrapper = match segment.ident.to_string().as_str() {
            "Box" => quote!(::std::boxed::Box),
            "Option" => quote!(::core::option::Option),
            "Vec" => quote!(::std::vec::Vec),
            _ => return Some((quote!(Self), quote!(#rt::repr::BackRef))),
        };
        let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
            return None;
        };
        let syn::GenericArgument::Type(inner) = args.args.first()? else {
            return None;
        };
        let (expected, shape) = Self::link(inner, rt)?;
        let shape = if segment.ident == "Box" {
            shape
        } else {
            quote!(#wrapper<#shape>)
        };
        Some((quote!(#wrapper<#expected>), shape))
    }
}

struct FieldTypes<'a> {
    container: &'a Ident,
    recursive: bool,
    params: HashSet<Ident>,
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
    let mut recursion = Recursion::default();
    let mut unit = TokenStream::new();
    let mut layout = None;
    let (repr, shape, size, write, read) = match input.data {
        Data::Union(_) => {
            return Err(Error::new(
                ident.span(),
                "JS conversion requires a struct or enum",
            ));
        }
        Data::Struct(data) => {
            let mut product = Product::parse(&data.fields, &case, None)?;
            product.add_bounds(&ident, &mut generics, &rt);

            layout = product.layout(&rt);
            let pattern = product.pattern(&quote!(Self));
            let write = product.write();
            let size = product.size(&rt, quote!(0usize));
            let shape = product
                .included()
                .any(|f| matches!(f.mode, Mode::Recursive))
                .then(|| product.representation(&rt, Some(&mut recursion)));
            (
                product.representation(&rt, None),
                quote!(#shape),
                quote! {
                    if let Some(size) = <Self::Repr as #rt::Repr>::BYTE_SIZE { return Ok(size); }
                    let #pattern = self;
                    #size
                },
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
            let mut shape = quote!(#rt::repr::End);
            let mut tags = Vec::new();
            let indexed = !tagged && (1..=64).contains(&data.variants.len());
            let index_ty = match data.variants.len() {
                0..=255 => quote!(u8),
                256..=65535 => quote!(u16),
                _ => quote!(u32),
            };
            for (index, v) in data.variants.iter().enumerate().rev() {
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
                    if indexed {
                        repr = quote!(#rt::repr::Variant<#name, (), #repr>);
                    }
                    writes.push(quote!(#ctor => out.write_str(#name)));
                    sizes.push(quote!(#ctor => Ok(4 + #name.len())));
                    reads.push(quote!(#name => Ok(#ctor)));
                    continue;
                }
                let mut product = Product::parse(&v.fields, &case, Some(tag))?;
                product.add_bounds(&ident, &mut generics, &rt);
                let pat = product.pattern(&ctor);
                let ty = product.representation(&rt, None);
                repr = quote!(#rt::repr::Variant<#name, #ty, #repr>);
                let wire = product.representation(&rt, Some(&mut recursion));
                shape = quote!(#rt::repr::Variant<#name, #wire, #shape>);
                let size = product.size(&rt, quote!(::core::mem::size_of::<#index_ty>()));
                sizes.push(quote!(#pat => { #size }));
                let fields = product.write();
                let body = if product.positional {
                    quote!(out.object()?; out.payload(|out| { #fields Ok(()) })?;)
                } else {
                    fields
                };
                writes.push(
                    quote!(#pat => out.variant(#index as #index_ty, #tag, #name, |out| {
                        #body
                        Ok(())
                    })),
                );
                let construct = product.read(&ctor);
                let read = if product.positional {
                    quote!(input.payload(|input| { #construct }))
                } else {
                    quote!({ #construct })
                };
                reads.push(quote!(#index => #read));
                tags.push(name);
            }
            let write = quote!(match self { #(#writes,)* });
            if tagged {
                tags.reverse();
                (
                    quote!(#rt::repr::Tagged<#tag, #repr>),
                    quote!(#rt::repr::Tagged<#tag, #shape>),
                    quote!(match self { #(#sizes,)* }),
                    write,
                    quote!(match input.variant::<#index_ty>(#tag, stringify!(#ident), &[#(#tags),*])? {
                        #(#reads,)*
                        _ => unreachable!(),
                    }),
                )
            } else {
                if indexed {
                    let variants = data.variants.iter().map(|v| &v.ident).collect::<Vec<_>>();
                    let indices = (0..data.variants.len() as u32).collect::<Vec<_>>();
                    let (imp, args, where_) = generics.split_for_impl();
                    unit = quote! {
                        unsafe impl #imp #rt::abi::UnitEnum for #ident #args #where_ {
                            type Names = #rt::repr::UnitEnum<{stringify!(#ident)}, #repr>;
                            fn index(&self) -> u32 {
                                match self { #(Self::#variants => #indices,)* }
                            }
                            fn from_index(index: u32) -> ::core::result::Result<Self, #rt::JsError> {
                                match index {
                                    #(#indices => Ok(Self::#variants),)*
                                    _ => Err(#rt::JsError::new("invalid variant index")),
                                }
                            }
                        }
                    };
                }
                (
                    quote!(::std::string::String),
                    TokenStream::new(),
                    quote!(match <Self::Repr as #rt::Repr>::BYTE_SIZE {
                        Some(size) => Ok(size),
                        None => match self { #(#sizes,)* },
                    }),
                    write,
                    quote!(match <::std::string::String as #rt::Js>::decode(input)?.as_str() {
                        #(#reads,)*
                        unknown => Err(#rt::JsError::new(format!("unknown {} variant `{unknown}`", stringify!(#ident)))),
                    }),
                )
            }
        }
    };
    let (imp, args, where_) = generics.split_for_impl();
    let layout_type = layout.as_ref().map(|_| quote! { type Layout = Self; });
    let layout = layout.map(|checks| {
        quote! {
            unsafe impl #imp #rt::convert::Layout<Self> for #ident #args #where_ {
                #checks
            }
        }
    });
    let recursive = (recursion.found && !recursion.unsupported).then(|| {
        let mut bounds = generics.clone();
        let predicates = &mut bounds.make_where_clause().predicates;
        predicates.push(parse_quote!(Self: 'static));
        for ty in recursion.bounds {
            predicates.push(parse_quote!(#ty: 'static));
        }
        let (imp, args, where_) = bounds.split_for_impl();
        let checks = recursion.checks;
        quote! {
            unsafe impl #imp #rt::abi::Recursive for #ident #args #where_ {
                type Shape = #shape;
                fn supported() -> bool { #(#checks)&&* }
            }
        }
    });
    Ok(quote! {
        #unit
        #recursive
        #layout
        unsafe impl #imp #rt::Js for #ident #args #where_ {
            type Repr = #repr;
            #layout_type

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
