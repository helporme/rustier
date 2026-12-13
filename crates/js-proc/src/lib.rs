//! Derive macros for converting structs and enums to and from JavaScript.
//!
//! Import these macros from `rustier` together with the traits they
//! implement. Both derives understand the same `#[js]` attributes.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use rustier_js_syntax::ParsedJsMacro;

mod derive;

/// Derives `rustier::ToJs` for a struct or enum.
///
/// A struct with named fields becomes an object with one property per
/// field. A tuple struct becomes an array in field order, even if it has
/// only one field. A unit struct becomes an empty object.
///
/// An enum with only unit variants becomes a string containing the variant
/// name. If any variant has fields, every variant becomes an object with a
/// `type` property naming the variant. Named fields are properties of that
/// object. Tuple fields go in an array under the `values` property.
///
/// # Attributes
///
/// * `#[js(case = "camelCase")]` or `#[js(case = "snake_case")]` on a
///   struct or enum changes the spelling of named fields and variants.
///   By default, the Rust names are used.
/// * `#[js(rename = "name")]` on a named field or variant overrides `case`.
/// * `#[js(tag = "kind")]` on an enum changes the tag from `type` to `kind`.
/// * `#[js(skip)]` omits a field. In a tuple, the following elements
///   shift left to fill the gap.
/// * `#[js(handle)]` moves the field into an opaque Rust handle instead of
///   converting it. Its type must be `'static` but need not implement `ToJs`.
///
/// Names must be unique after renaming and must not conflict with the tag.
/// A field cannot have both `skip` and `handle`.
///
/// # Examples
///
/// The following value becomes `{ fileName: "notes.txt", size: 12 }`:
///
/// ```
/// use rustier::{JsError, JsEnv, JsValue, ToJs};
///
/// #[derive(ToJs)]
/// #[js(case = "camelCase")]
/// struct FileInfo {
///     file_name: String,
///     #[js(rename = "size")]
///     byte_count: u32,
/// }
///
/// fn info(env: JsEnv) -> Result<JsValue, JsError> {
///     let file = FileInfo { file_name: "notes.txt".into(), byte_count: 12 };
///     file.to_js(env)
/// }
/// ```
#[proc_macro_derive(ToJs, attributes(js))]
pub fn derive_to_js(input: TokenStream) -> TokenStream {
    derive::expand(syn::parse_macro_input!(input), derive::Direction::Write)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `rustier::FromJs` for a struct or enum.
///
/// Named fields are read from the object's own properties. Inherited
/// properties do not count, and extra properties are ignored. A missing
/// `Option<T>` field becomes `None`. Other required fields must be present
/// even if their type accepts `undefined`.
///
/// A tuple struct requires an array with exactly one element per field
/// that is not skipped. Each element must be an own property of the array.
/// A unit struct requires an object.
///
/// An enum with only unit variants is read from a string. Otherwise the
/// variant name is read from the object's `type` property. Named fields
/// are read from the same object and tuple fields from its `values` array.
/// An unknown variant name is an error.
///
/// # Attributes
///
/// * `#[js(case = "camelCase")]` or `#[js(case = "snake_case")]` on a
///   struct or enum changes how field and variant names are matched.
/// * `#[js(rename = "name")]` gives a named field or variant an exact
///   spelling, overriding `case`.
/// * `#[js(tag = "kind")]` reads the variant name from `kind` instead of `type`.
/// * `#[js(skip)]` initializes the field with [`Default::default`] without
///   reading a property or consuming an array element.
/// * `#[js(handle)]` takes a value of the field's type out of a Rust
///   handle. The type must be `'static` but need not implement `FromJs`.
///   The property must be present and the handle must not be empty or
///   borrowed. A field cannot have both `skip` and `handle`.
///
/// Taking a value from a handle is not undone if a later field fails
/// to convert.
///
/// # Examples
///
/// Reading `{ kind: "move", values: [3, 4] }` produces `Command::Move(3, 4)`.
/// The unit variant is also tagged: `{ kind: "stop" }`.
///
/// ```
/// use rustier::{FromJs, JsError, JsValue};
///
/// #[derive(FromJs)]
/// #[js(tag = "kind", case = "camelCase")]
/// enum Command {
///     Move(i32, i32),
///     Stop,
/// }
///
/// fn read_command(value: JsValue) -> Result<Command, JsError> {
///     Command::from_js(value)
/// }
/// ```
#[proc_macro_derive(FromJs, attributes(js))]
pub fn derive_from_js(input: TokenStream) -> TokenStream {
    derive::expand(syn::parse_macro_input!(input), derive::Direction::Read)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Expands a deferred call using the runtime crate supplied by `js!`.
#[doc(hidden)]
#[proc_macro]
pub fn __expand_js(tokens: TokenStream) -> TokenStream {
    let mut tokens = proc_macro2::TokenStream::from(tokens).into_iter();
    let Some(runtime) = tokens.next() else {
        return quote!(compile_error!("missing Rustier runtime")).into();
    };
    expand(quote!(#runtime), tokens.collect()).into()
}

/// Executes `js!` using the environment supplied by the enclosing `rs` call.
#[doc(hidden)]
#[proc_macro]
pub fn __js_in_rs(tokens: TokenStream) -> TokenStream {
    let call = expand(quote!(::rustier), tokens.into());
    quote!(#call.at(__rustier_env)).into()
}

fn expand(
    runtime: proc_macro2::TokenStream,
    tokens: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let mut tokens = tokens.into_iter().peekable();
    let analyzed = tokens.peek().and_then(|token| match token {
        proc_macro2::TokenTree::Literal(literal) => match literal.to_string().as_str() {
            "0__rustier_output" => Some(false),
            "1__rustier_output" => Some(true),
            _ => None,
        },
        _ => None,
    });
    if analyzed.is_some() {
        tokens.next();
    }
    let ParsedJsMacro { body, inputs } = match ParsedJsMacro::parse(tokens.collect()) {
        Ok(snippet) => snippet,
        Err(message) => return quote!(compile_error!(#message)),
    };
    let boundary = format_ident!("{}", rustier_js_syntax::symbol(&body));
    let (output, convert) = if analyzed.unwrap_or_else(|| rustier_js_syntax::returns_value(&body)) {
        (quote!(#runtime::JsValue), quote!())
    } else {
        (quote!(()), quote!(.map(::core::mem::drop)))
    };
    let args: Vec<_> = (0..inputs.len())
        .map(|i| format_ident!("arg_{i}"))
        .collect();
    let count = args.len();
    let call = quote! {
        struct Call<'a>([#runtime::__private::Input<'a>; #count]);

        unsafe extern "Rust" {
            fn #boundary(env: #runtime::JsEnv, #(#args: #runtime::__private::Input<'_>),*)
                -> ::std::result::Result<#runtime::JsValue, #runtime::JsError>;
        }

        impl #runtime::JsMacro for Call<'_> {
            type Output = #output;

            fn at(self, env: #runtime::JsEnv) -> ::std::result::Result<Self::Output, #runtime::JsError> {
                let [#(#args),*] = self.0;
                unsafe { #boundary(env, #(#args),*) } #convert
            }
        }
        impl Call<'_> {
            fn at(self, env: #runtime::JsEnv) -> ::std::result::Result<#output, #runtime::JsError> {
                #runtime::JsMacro::at(self, env)
            }
        }
        #[allow(unused_imports)]
        use #runtime::__private::CaptureOwned as _;
        Call([#(#runtime::__private::Capture(#args).capture()),*])
    };
    quote!(match (#({ #inputs },)*) {
        (#(#args,)*) => { #call }
    })
}
