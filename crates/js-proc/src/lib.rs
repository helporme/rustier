//! Macros for calling JavaScript and converting Rust values through `rustier`.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use rustier_js_syntax::{JsOutput, ParsedJsMacro};

mod derive;

/// Implements `rustier::Js` for a struct or enum.
///
/// Named structs become JavaScript objects, tuple structs become arrays,
/// and unit structs become empty objects. Each field must implement `Js`
/// unless it is skipped. When reading an object, Rustier ignores extra
/// properties and reads only own properties. Missing `Option` fields
/// become `None`.
///
/// # Examples
///
/// The following struct represents an object such as
/// `{ displayName: "Ada", id: 42 }`:
///
/// ```
/// use rustier::{Js, JsError, JsValue};
///
/// #[derive(Js)]
/// #[js(case = "camelCase")]
/// struct User {
///     display_name: String,
///     #[js(rename = "id")]
///     user_id: u32,
///     #[js(skip)]
///     cached: bool,
/// }
///
/// fn read_user(value: JsValue) -> Result<User, JsError> {
///     let user = value.to::<User>()?;
///     assert!(!user.cached); // Skipped fields get their default value.
///     Ok(user)
/// }
/// ```
///
/// # Enums
///
/// If all variants are unit variants, the JavaScript value is the variant
/// name as a string. Otherwise **every** variant is an object with a `type`
/// property naming the variant. Named fields are properties of that object.
/// Tuple fields form an array under `values`, even for a single field.
///
/// ```
/// use rustier::Js;
///
/// #[derive(Js)]
/// #[js(tag = "kind", case = "snake_case")]
/// enum Event {
///     Ready,                  // { kind: "ready" }
///     MoveTo { x: i32 },      // { kind: "move_to", x: 5 }
///     #[js(rename = "text")]
///     Message(String),        // { kind: "text", values: ["hello"] }
/// }
/// ```
///
/// # Attributes
///
/// * `#[js(case = "camelCase")]` or `#[js(case = "snake_case")]` on a
///   struct or enum changes field and variant names in both directions.
///   By default, Rustier uses the Rust names.
/// * `#[js(rename = "name")]` on a named field or variant overrides `case`.
/// * `#[js(skip)]` omits a field when writing and uses `Default::default()`
///   when reading. Skipped tuple fields do not occupy an array index.
/// * `#[js(tag = "kind")]` on an enum changes the tag property from `type`
///   to `kind`. The tag must not conflict with a field name or, for tuple
///   variants, with `values`.
#[proc_macro_derive(Js, attributes(js))]
pub fn derive_js(input: TokenStream) -> TokenStream {
    derive::expand(syn::parse_macro_input!(input))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[doc(hidden)]
#[proc_macro]
pub fn __expand_js(tokens: TokenStream) -> TokenStream {
    let mut tokens = proc_macro2::TokenStream::from(tokens).into_iter();
    let Some(runtime) = tokens.next() else {
        return quote!(compile_error!("missing Rustier runtime")).into();
    };
    expand(quote!(#runtime), tokens.collect()).into()
}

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
    let parsed = match ParsedJsMacro::parse(tokens.collect()) {
        Ok(snippet) => snippet,
        Err(message) => return quote!(compile_error!(#message)),
    };
    let kind = parsed.output_kind(analyzed);
    let boundary = format_ident!("{}", kind.symbol(&parsed.body));
    let inputs = parsed.inputs;
    let output = match (kind, parsed.output) {
        (_, Some(ty)) => quote!(#ty),
        (JsOutput::Discard, None) => quote!(()),
        (JsOutput::Value, None) => quote!(#runtime::JsValue),
    };
    let args: Vec<_> = (0..inputs.len())
        .map(|i| format_ident!("arg_{i}"))
        .collect();
    let count = args.len();
    let arguments = args
        .iter()
        .rev()
        .fold(quote!(()), |tail, arg| quote!((#arg, #tail)));
    let shapes = args.iter().rev().fold(
        quote!(#runtime::__private::Probe::of(&()).shape()),
        |tail, arg| quote!(#runtime::__private::Probe::of(&#arg).shape().pair(#tail)),
    );
    let call = quote! {
        unsafe extern "Rust" {
            fn #boundary(signature: ::core::any::TypeId) -> #runtime::__private::Adapter;
        }

        #runtime::__private::Call(move |env: #runtime::JsEnv| {
            use #runtime::__private::DefaultShape as _;
            #(let #args = #runtime::__private::Probe::of(&#args).argument(#args);)*
            let (__result, __finish) = #runtime::__private::Probe::<#output>::output().result();
            unsafe {
                #runtime::__private::invoke::<#count, _, _, _, _>(
                    env, #shapes, __result.shape(),
                    #arguments, #boundary
                )
            }.map(__finish)
        })
    };
    quote!(match (#({ #inputs },)*) {
        (#(#args,)*) => { #call }
    })
}
