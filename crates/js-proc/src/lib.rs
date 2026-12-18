use proc_macro::TokenStream;
use quote::{format_ident, quote};
use rustier_js_syntax::{JsOutput, ParsedJsMacro};

mod derive;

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
