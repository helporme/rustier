use ra_ap_base_db::Crate;
use ra_ap_hir::{InFile, ModuleDef, ScopeDef, Semantics};
use ra_ap_hir_def::{
    AssocItemId, DefWithBodyId, MacroId, ModuleDefId, expr_store::ExpressionStore,
    nameres::crate_def_map,
};
use ra_ap_hir_ty::{InferenceResult, next_solver::Ty};
use ra_ap_syntax::{AstNode, AstPtr, WalkEvent, ast};

use super::{JsMacroSrc, RsModule, RsProgram};
use crate::db::Db;

impl RsProgram {
    /// Finds occurrences in the virtual crate used to type-check an inline Rust body.
    pub(crate) fn probe_js_calls(self, db: &dyn Db, probe: Crate) -> Vec<JsMacroSrc<'_>> {
        let inline = self.rustier_module(db).and_then(|root| {
            root.scope(db, None).into_iter().find_map(|(name, def)| {
                let ScopeDef::ModuleDef(ModuleDef::Module(module)) = def else {
                    return None;
                };
                if name.as_str() != "__private" {
                    return None;
                }
                module
                    .scope(db, None)
                    .into_iter()
                    .find_map(|(name, def)| match def {
                        ScopeDef::ModuleDef(ModuleDef::Macro(mac))
                            if name.as_str() == "__js_in_rs" =>
                        {
                            Some(mac)
                        }
                        _ => None,
                    })
            })
        });
        let definitions = [inline, self.js_macro_definition(db)]
            .map(|mac| mac.map(|mac| MacroId::from(mac).definition(db)));
        let sema = Semantics::new_dyn(db);
        let modules = crate_def_map(db, probe);
        let mut sites = Vec::new();
        let mut functions: Vec<_> = modules.modules[modules.root]
            .scope
            .declarations()
            .filter_map(|item| match item {
                ModuleDefId::FunctionId(id) => Some(id),
                _ => None,
            })
            .collect();
        while let Some(id) = functions.pop() {
            let source = sema.source(ra_ap_hir::Function::from(id)).unwrap();
            let owner = DefWithBodyId::FunctionId(id);
            let (store, map) = ExpressionStore::with_source_map(db, owner.into());
            for (_, block) in store.blocks(db) {
                let scope = &block.modules[block.root].scope;
                functions.extend(scope.declarations().filter_map(|item| match item {
                    ModuleDefId::FunctionId(id) => Some(id),
                    _ => None,
                }));
                for id in scope.impls() {
                    functions.extend(id.impl_items(db).items.iter().filter_map(|&(_, item)| {
                        match item {
                            AssocItemId::FunctionId(id) => Some(id),
                            _ => None,
                        }
                    }));
                }
            }

            for (ptr, expansion) in map.macro_calls() {
                if ptr.file_id == source.file_id
                    && definitions.contains(&Some(expansion.loc(db).def))
                {
                    sites.push(JsMacroSrc::new(db, ptr, owner));
                }
            }
        }
        sites.sort_by_key(|site| site.call(db).value.text_range().start());
        sites
    }
}

#[salsa::tracked]
impl<'db> RsModule<'db> {
    /// Resolved `js!` occurrences in this module, excluding its child modules.
    #[salsa::tracked(returns(ref))]
    pub fn js_macros(self, db: &'db dyn Db) -> Vec<JsMacroSrc<'db>> {
        let Some(js) = self.program(db).js_macro_definition(db) else {
            return Vec::new();
        };
        let sema = Semantics::new_dyn(db);
        let source = sema.module_definition_node(self.src(db));
        let mut walk = source.value.preorder();
        let mut sites = Vec::new();

        while let Some(event) = walk.next() {
            let WalkEvent::Enter(node) = event else {
                continue;
            };
            if node != source.value && ast::Module::can_cast(node.kind()) {
                walk.skip_subtree();
                continue;
            }
            let Some(call) = ast::MacroCall::cast(node) else {
                continue;
            };
            if sema.resolve_macro_call(&call) != Some(js) {
                continue;
            }

            let owner = sema.store_owner_for(InFile::new(source.file_id, call.syntax()));
            if let Some(ra_ap_hir::ExpressionStoreOwner::Body(owner)) = owner
                && let Ok(owner) = DefWithBodyId::try_from(owner)
            {
                sites.push(JsMacroSrc::new(
                    db,
                    InFile::new(source.file_id, AstPtr::new(&call)),
                    owner,
                ));
            }
        }
        sites
    }
}

impl<'db> JsMacroSrc<'db> {
    /// The positional JavaScript body and its Rust interpolation expressions.
    pub(crate) fn parse(self, db: &'db dyn Db) -> Option<rustier_js_syntax::ParsedJsMacro> {
        let tree = Semantics::new_dyn(db).to_node(self.call(db)).token_tree()?;
        let source = tree.syntax().text().to_string();
        rustier_js_syntax::ParsedJsMacro::parse(
            source.get(1..source.len().checked_sub(1)?)?.parse().ok()?,
        )
        .ok()
    }

    /// Rust types at this call site, before applying any runtime conversion rules.
    pub(crate) fn inferred_inputs(self, db: &'db dyn Db) -> Option<Vec<Ty<'db>>> {
        let sema = Semantics::new_dyn(db);
        let ptr = self.call(db);
        let call = sema.to_node(ptr);
        let owner = self.body(db);
        let (_, map) = ExpressionStore::with_source_map(db, owner.into());
        let file = map.expansion(InFile::new(ptr.file_id, &call))?.into();
        let expansion = sema.parse_or_expand(file);
        let root = expansion.descendants().find_map(ast::Expr::cast)?;
        let (file, root) = if let ast::Expr::MacroExpr(forward) = root {
            let call = forward.macro_call()?;
            let inner = map.expansion(InFile::new(file, &call))?.into();
            let expr = sema
                .parse_or_expand(inner)
                .descendants()
                .find_map(ast::Expr::cast)?;
            (inner, expr)
        } else {
            (file, root)
        };
        let capture = match root {
            ast::Expr::MatchExpr(expr) => expr,
            ast::Expr::MethodCallExpr(at) => ast::MatchExpr::cast(at.receiver()?.syntax().clone())?,
            _ => return None,
        };
        let inputs = ast::TupleExpr::cast(capture.expr()?.syntax().clone())?;
        let inference = InferenceResult::of(db, owner);
        inputs
            .fields()
            .map(|arg| {
                let id = map.node_expr(InFile::new(file, &arg))?;
                Some(inference.expr_or_pat_ty(id))
            })
            .collect()
    }
}
