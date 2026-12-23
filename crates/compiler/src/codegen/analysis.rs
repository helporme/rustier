//! In-memory analysis probes and their mapping to macro body parts.

use crate::{
    db::Db,
    ir::runtime::{RsMacro, RsPart, RsType},
};

use ra_ap_syntax::{
    AstNode, Edition, SourceFile, TextRange, TextSize,
    ast::{self, HasModuleItem, HasName},
};

use super::fragment::{FragmentOnce, FragmentPrint, frag, fragment};

pub(crate) struct AnalysisSource {
    pub text: String,
    pub source_map: Vec<(TextRange, usize)>,
}

impl AnalysisSource {
    fn new(text: String, parts: &[RsPart], prefix: &str) -> Self {
        let parsed = SourceFile::parse(&text, Edition::CURRENT);
        let mut source_map = Vec::new();

        for item in parsed.tree().items() {
            let ast::Item::Fn(function) = item else {
                continue;
            };
            if !function
                .name()
                .is_some_and(|name| matches!(name.text(), "__rustier_probe" | "__rustier_check"))
            {
                continue;
            }

            let Some(closure) = function
                .syntax()
                .descendants()
                .find_map(ast::ClosureExpr::cast)
            else {
                continue;
            };
            let Some(ast::Expr::BlockExpr(body)) = closure.body() else {
                continue;
            };
            let Some(open) = body.stmt_list().and_then(|body| body.l_curly_token()) else {
                continue;
            };
            let Some(parameters) = closure.param_list() else {
                continue;
            };
            let mut parameters = parameters.params();
            let mut offset = open.text_range().end() + TextSize::of(prefix);

            for (part, value) in parts.iter().enumerate() {
                let len = match value {
                    RsPart::Text(text) => TextSize::of(text),
                    RsPart::Env => TextSize::of("__rustier_env"),
                    RsPart::Input => {
                        let Some(param) = parameters.next() else {
                            break;
                        };
                        let Some(name) = param.pat() else { break };
                        source_map.push((param.syntax().text_range(), part));
                        name.syntax().text_range().len()
                    }
                };

                source_map.push((TextRange::at(offset, len), part));
                offset += len;
            }
        }

        Self { text, source_map }
    }
}

impl<'db> RsMacro<'db> {
    pub(crate) fn render_analysis_rs(
        self,
        db: &'db dyn Db,
        types: Option<&[RsType]>,
        output: Option<RsType>,
    ) -> AnalysisSource {
        let fallible_check = output.is_some() && self.returns_result(db);
        let wrapper = (fallible_check && self.needs_ok(db))
            .then_some(("::std::result::Result::Ok({", "})"))
            .unwrap_or_default();
        let text = fragment(|p| {
            for (index, output) in std::iter::once(None).chain(output.map(Some)).enumerate() {
                if index == 0 && fallible_check {
                    continue;
                }
                let name = if index == 0 {
                    "__rustier_probe"
                } else {
                    "__rustier_check"
                };
                frag!(
                    fn ~{name}(__rustier_env: ::rustier::JsEnv) ~{"{"}@
                    #[allow(unused_imports)]@
                    use ::rustier::prelude::*;@
                    #[allow(unused_imports)]@
                    use ::rustier::__private::__js_in_rs as js;@
                    let __rustier_snippet = |
                )
                .apply(p);

                for (input, _) in self
                    .body(db)
                    .iter()
                    .filter(|value| matches!(value, RsPart::Input))
                    .enumerate()
                {
                    if input != 0 {
                        frag!(, ~).apply(p);
                    }

                    let annotation = types.map(|types| frag!(: ~{types[input].render()}));
                    frag!(__rustier_arg_{input}{annotation}).apply(p);
                }

                let output = output.map(|ty| {
                    fragment(move |p| {
                        frag!(~-> ~).apply(p);
                        if self.returns_result(db) {
                            self.render_result_type(db).apply(p);
                        } else {
                            ty.render().apply(p);
                        }
                    })
                });
                frag!(|{output} ~{"{"}{wrapper.0}).apply(p);
                self.render_body(db).apply(p);

                frag!(@{wrapper.1}{"};"}@).apply(p);

                if fallible_check {
                    let generics = fragment(|p| {
                        for index in 0..types.unwrap().len() {
                            frag!(A{index},).apply(p);
                        }
                    });
                    let inputs = fragment(|p| {
                        for index in 0..types.unwrap().len() {
                            frag!(A{index},).apply(p);
                        }
                    });
                    frag!(
                        fn __rustier_check_error<T, E, F, {generics}>(_: F)
                        where
                            E: Into<::std::boxed::Box<dyn ::std::error::Error + Send + Sync + 'static>>,
                            F: FnOnce({inputs}) -> ::std::result::Result<T, E>
                        {{}}@
                        __rustier_check_error(__rustier_snippet);@
                    ).apply(p);
                }

                frag!({"}"}@).apply(p);
            }
        })
        .print();

        AnalysisSource::new(text, self.body(db), wrapper.0)
    }
}
