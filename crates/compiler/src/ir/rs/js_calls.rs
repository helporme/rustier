use ra_ap_base_db::Crate;
use ra_ap_hir::{InFile, Semantics};
use ra_ap_hir_def::{
    DefWithBodyId, MacroId, ModuleDefId,
    expr_store::ExpressionStore,
    nameres::crate_def_map,
    signatures::{ConstSignature, FunctionSignature, StaticFlags, StaticSignature},
};
use ra_ap_hir_ty::{
    InferenceResult,
    next_solver::{
        DbInterner, EarlyBinder, GenericArgs, Ty, TypingMode,
        infer::{DbInternerInferExt, traits::ObligationCause},
        obligation_ctxt::ObligationCtxt,
    },
};
use ra_ap_syntax::{AstNode, AstPtr, WalkEvent, ast, ast::HasArgList};

use super::{JsMacroSrc, RsModule, RsProgram};
use crate::db::Db;

impl RsProgram {
    /// Finds occurrences in the virtual crate used to type-check an inline Rust body.
    pub(crate) fn probe_js_calls(self, db: &dyn Db, probe: Crate) -> Vec<JsMacroSrc<'_>> {
        let symbols = self.js_symbols(db);
        let definitions = [symbols.inline, symbols.mac]
            .map(|mac| mac.map(|mac| MacroId::from(mac).definition(db)));
        let modules = crate_def_map(db, probe);
        let mut sites = Vec::new();
        let body = |item: ModuleDefId| match item {
            ModuleDefId::FunctionId(id) if FunctionSignature::of(db, id).has_body() => {
                Some(DefWithBodyId::FunctionId(id))
            }
            ModuleDefId::ConstId(id) if ConstSignature::of(db, id).has_body() => {
                Some(DefWithBodyId::ConstId(id))
            }
            ModuleDefId::StaticId(id)
                if StaticSignature::of(db, id)
                    .flags
                    .contains(StaticFlags::HAS_BODY) =>
            {
                Some(DefWithBodyId::StaticId(id))
            }
            _ => None,
        };
        let mut bodies: Vec<_> = modules.modules[modules.root]
            .scope
            .declarations()
            .filter_map(body)
            .collect();
        while let Some(owner) = bodies.pop() {
            let (store, map) = ExpressionStore::with_source_map(db, owner.into());
            for (_, module) in store.blocks(db).flat_map(|(_, block)| block.modules()) {
                let scope = &module.scope;
                for item in scope.declarations() {
                    if let ModuleDefId::TraitId(id) = item {
                        bodies.extend(
                            id.trait_items(db)
                                .items
                                .iter()
                                .filter_map(|&(_, item)| body(item.into())),
                        );
                    } else if let Some(owner) = body(item) {
                        bodies.push(owner);
                    }
                }
                for id in scope.impls() {
                    bodies.extend(
                        id.impl_items(db)
                            .items
                            .iter()
                            .filter_map(|&(_, item)| body(item.into())),
                    );
                }
            }

            for (ptr, expansion) in map.macro_calls() {
                if definitions.contains(&Some(expansion.loc(db).def)) {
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

    pub fn js_reprs(
        self,
        db: &'db dyn Db,
        program: RsProgram,
        args: GenericArgs<'db>,
    ) -> Option<(Vec<Ty<'db>>, Ty<'db>)> {
        let sema = Semantics::new_dyn(db);
        let ptr = self.call(db);
        let call = sema.to_node(ptr);
        let owner = self.body(db);
        let (_, map) = ExpressionStore::with_source_map(db, owner.into());
        let expand = |file, call: &ast::MacroCall| {
            let file = map.expansion(InFile::new(file, call))?.into();
            let expr = sema
                .parse_or_expand(file)
                .descendants()
                .find_map(ast::Expr::cast)?;
            Some((file, expr))
        };
        let (mut file, mut root) = expand(ptr.file_id, &call)?;
        if let ast::Expr::MacroExpr(forward) = &root {
            (file, root) = expand(file, &forward.macro_call()?)?;
        }
        let capture = root.syntax().descendants().find_map(ast::MatchExpr::cast)?;
        let invoke = capture
            .match_arm_list()?
            .syntax()
            .descendants()
            .filter_map(ast::CallExpr::cast)
            .find(|call| {
                matches!(call.expr(), Some(ast::Expr::PathExpr(path)) if
                    path.path().and_then(|path| path.segment()?.name_ref())
                        .is_some_and(|name| name.text() == "invoke"))
            })?;

        let inference = InferenceResult::of(db, owner);
        let interner = DbInterner::new_with(db, program.root(db));
        let infcx = interner.infer_ctxt().build(TypingMode::PostAnalysis);
        let env = db.trait_environment(owner.generic_def(db));
        let shape = |expr: ast::Expr| {
            let id = map.node_expr(InFile::new(file, &expr))?;
            let ty = inference.expr_or_pat_ty(id).as_adt()?.1.types().nth(1)?;
            let ty = if args.is_empty() {
                ty
            } else {
                EarlyBinder::bind(ty)
                    .instantiate(interner, args)
                    .skip_norm_wip()
            };
            ObligationCtxt::new(&infcx)
                .deeply_normalize(&ObligationCause::dummy(), env, ty)
                .ok()
                .filter(|ty| !ty.references_non_lt_error())
        };
        let inputs = ast::TupleExpr::cast(capture.expr()?.syntax().clone())?;
        let mut params = invoke.arg_list()?.args().skip(1);
        let mut fields = shape(params.next()?)?;
        let output = shape(params.next()?)?;
        let mut types = Vec::new();
        for _ in inputs.fields() {
            let pair = fields.as_tuple()?;
            types.push(pair[0]);
            fields = pair[1];
        }

        Some((types, output))
    }
}
