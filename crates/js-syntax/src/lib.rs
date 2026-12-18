//! Parsing and naming the JavaScript bodies of `js!` invocations.
//!
//! The compiler and the procedural macro use the same [`ParsedJsMacro`]
//! representation so that both can compute the same link name without
//! evaluating any Rust expressions.

use oxc_ast::ast::{FunctionBody, ReturnStatement};
use oxc_ast_visit::Visit;
use proc_macro2::{Delimiter, LineColumn, Spacing, Span, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};

/// A JavaScript function body and the Rust expressions passed to it.
pub struct ParsedJsMacro {
    pub output: Option<syn::Type>,
    /// The rendered JavaScript, with interpolations replaced by references
    /// to positional parameters.
    pub body: String,
    /// The contents of each `@{...}` in source order, without the braces.
    pub inputs: Vec<TokenStream>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum JsOutput {
    Discard,
    Value,
}

impl JsOutput {
    pub fn symbol(self, body: &str) -> String {
        match self {
            Self::Discard => format!("{}_discard", symbol(body)),
            Self::Value => symbol(body),
        }
    }
}

impl ParsedJsMacro {
    pub fn output_kind(&self, analyzed: Option<bool>) -> JsOutput {
        if self.output.is_some() || analyzed.unwrap_or_else(|| returns_value(&self.body)) {
            JsOutput::Value
        } else {
            JsOutput::Discard
        }
    }

    /// Parses the tokens inside a `js!` invocation.
    ///
    /// A single brace-delimited group is returned as an object expression.
    /// Other input is treated as a function body. This does not check the
    /// syntax of the JavaScript or the interpolated Rust expressions.
    ///
    /// # Errors
    ///
    /// Returns an error if `@` is not followed by a nonempty brace-delimited
    /// group or a JavaScript identifier starts with `__rustier_input_`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rustier_js_syntax::{ParsedJsMacro, returns_value};
    ///
    /// let tokens = "{ x: @{first}, y: @{second} }".parse().unwrap();
    /// let call = ParsedJsMacro::parse(tokens).unwrap();
    /// assert_eq!(call.inputs[0].to_string(), "first");
    /// assert_eq!(call.inputs[1].to_string(), "second");
    /// assert!(returns_value(&call.body));
    /// ```
    pub fn parse(stream: TokenStream) -> Result<Self, &'static str> {
        let typed = |input: ParseStream| {
            let ty = input.parse::<syn::Type>()?;
            input.parse::<syn::Token![;]>()?;
            Ok((Some(ty), input.parse::<TokenStream>()?))
        };
        let (output, stream) = typed.parse2(stream.clone()).unwrap_or((None, stream));

        let expression = matches!(
            stream.clone().into_iter().collect::<Vec<_>>().as_slice(),
            [TokenTree::Group(group)] if group.delimiter() == Delimiter::Brace
        );
        let mut inputs = Vec::new();
        let mut body = String::new();
        render(stream, &mut body, &mut inputs)?;
        if expression {
            body = format!("return ({body});");
        }
        Ok(Self {
            output,
            body,
            inputs,
        })
    }
}

/// Returns the Rust link name for a rendered JavaScript function body.
///
/// Pass [`ParsedJsMacro::body`], not the original token stream. Calls that
/// differ only in their interpolated Rust expressions share a link name.
///
/// # Examples
///
/// ```
/// use rustier_js_syntax::{ParsedJsMacro, symbol};
///
/// let a = ParsedJsMacro::parse("return @{a}".parse().unwrap()).unwrap();
/// let b = ParsedJsMacro::parse("return @{b}".parse().unwrap()).unwrap();
/// assert_eq!(symbol(&a.body), symbol(&b.body));
/// ```
pub fn symbol(body: &str) -> String {
    format!("__rustier_js_{}", blake3::hash(body.as_bytes()).to_hex())
}

/// Returns `true` if `body` contains a `return` with a value outside
/// nested functions.
///
/// A single such statement suffices, even if not all paths return a value.
/// This function does not validate the JavaScript.
///
/// # Examples
///
/// ```
/// use rustier_js_syntax::returns_value;
///
/// assert!(returns_value("if (ready) return 1;"));
/// assert!(!returns_value("return;"));
/// assert!(!returns_value("function inner() { return 1; }"));
/// ```
pub fn returns_value(body: &str) -> bool {
    struct ReturnsValue(bool);

    impl<'a> Visit<'a> for ReturnsValue {
        fn visit_function_body(&mut self, _: &FunctionBody<'a>) {}

        fn visit_return_statement(&mut self, statement: &ReturnStatement<'a>) {
            self.0 |= statement.argument.is_some();
        }
    }

    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, body, oxc_span::SourceType::mjs())
        .with_options(oxc_parser::ParseOptions {
            allow_return_outside_function: true,
            ..Default::default()
        })
        .parse();
    let mut visitor = ReturnsValue(false);
    visitor.visit_program(&parsed.program);
    visitor.0
}

#[derive(Default)]
struct Location {
    line_col: Option<LineColumn>,
    byte: Option<usize>,
}

impl Location {
    fn endpoints(span: Span) -> (Self, Self) {
        let start = span.start();
        let end = span.end();
        let bytes = span.byte_range();
        let located = start < end;
        let has_bytes = !bytes.is_empty();
        (
            Self {
                line_col: located.then_some(start),
                byte: has_bytes.then_some(bytes.start),
            },
            Self {
                line_col: located.then_some(end),
                byte: has_bytes.then_some(bytes.end),
            },
        )
    }

    fn separator_after(&self, previous: &Self, joint: bool) -> &'static str {
        match (previous.line_col, self.line_col) {
            (Some(end), Some(start)) if end.line < start.line => "\n",
            (Some(end), Some(start)) if end != start => " ",
            (Some(_), Some(_)) => "",
            _ => match (previous.byte, self.byte) {
                // rust-analyzer can report byte ranges without line/column
                // locations, and split JavaScript operators at Rust token
                // boundaries (for example `===` into `==` and `=`).
                (Some(end), Some(start)) if end < start => " ",
                (Some(end), Some(start)) if end == start => "",
                _ if joint => "",
                _ => " ",
            },
        }
    }
}

fn render(
    stream: TokenStream,
    body: &mut String,
    inputs: &mut Vec<TokenStream>,
) -> Result<(), &'static str> {
    let mut tokens = stream.into_iter();
    let mut previous_end = Location::default();
    let mut joint = true;
    let mut initializer = false;
    while let Some(token) = tokens.next() {
        let (start, mut end) = Location::endpoints(token.span());
        body.push_str(start.separator_after(&previous_end, joint));

        joint = matches!(&token, TokenTree::Punct(p) if p.spacing() == Spacing::Joint);
        let after_equals = initializer;
        initializer = matches!(&token, TokenTree::Punct(p) if p.as_char() == '=');
        match token {
            TokenTree::Punct(p) if p.as_char() == '@' => {
                let Some(TokenTree::Group(group)) = tokens.next() else {
                    return Err("expected @{Rust expression}");
                };
                if group.delimiter() != Delimiter::Brace || group.stream().is_empty() {
                    return Err("expected @{Rust expression}");
                }
                (_, end) = Location::endpoints(group.span());
                joint = false;
                body.push_str(&format!("(__rustier_input_{})", inputs.len()));
                inputs.push(group.stream());
            }
            TokenTree::Group(group)
                if after_equals
                    && group.delimiter() == Delimiter::Brace
                    && matches!(
                        syn::parse2::<syn::Expr>(group.stream()),
                        Ok(syn::Expr::Macro(_) | syn::Expr::Call(_))
                    ) =>
            {
                body.push_str(&format!("(__rustier_input_{})", inputs.len()));
                inputs.push(group.stream());
            }
            TokenTree::Group(group) => {
                let (left, right) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::None => ("", ""),
                };
                body.push_str(left);
                render(group.stream(), body, inputs)?;
                body.push_str(right);
            }
            TokenTree::Ident(id) if id.to_string().starts_with("__rustier_input_") => {
                return Err("reserved js! parameter name");
            }
            other => body.push_str(&other.to_string()),
        }
        previous_end = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proc_macro2::Group;

    fn without_locations(stream: TokenStream) -> TokenStream {
        stream
            .into_iter()
            .map(|mut token| {
                if let TokenTree::Group(group) = token {
                    token = TokenTree::Group(Group::new(
                        group.delimiter(),
                        without_locations(group.stream()),
                    ));
                }
                token.set_span(Span::call_site());
                token
            })
            .collect()
    }

    #[test]
    fn source_less_tokens_keep_return_keywords_and_joined_operators() {
        for (source, returns) in [
            ("return Object.entries(@{input});", true),
            ("const x = @{input}; if (x != null) return x;", true),
            ("return @{input}?.child ?? 0;", true),
            ("function inner() { return 3; } inner();", false),
            ("return;", false),
            ("Object.assign(@{object}, @{fields});", false),
        ] {
            let parsed = ParsedJsMacro::parse(without_locations(source.parse().unwrap())).unwrap();
            assert_eq!(returns_value(&parsed.body), returns, "{}", parsed.body);
            for operator in ["?.", "??"] {
                if source.contains(operator) {
                    assert!(parsed.body.contains(operator), "{}", parsed.body);
                }
            }
        }
    }

    #[test]
    fn byte_ranges_preserve_adjacency_when_line_locations_are_missing() {
        let at = |byte| Location {
            byte: Some(byte),
            ..Location::default()
        };
        assert_eq!(at(3).separator_after(&at(3), false), "");
        assert_eq!(at(4).separator_after(&at(3), false), " ");
        assert_eq!(at(4).separator_after(&at(3), true), " ");
    }

    #[test]
    fn located_tokens_keep_line_sensitive_returns() {
        let parsed =
            ParsedJsMacro::parse("return\nObject.keys(@{input});".parse().unwrap()).unwrap();
        assert!(parsed.body.starts_with("return\n"));
        assert!(!returns_value(&parsed.body));
    }
}
