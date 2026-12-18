use std::collections::{HashMap, HashSet};

use ra_ap_hir::{Crate, Function, Impl};
use ra_ap_hir_def::{
    AssocItemId, CallableDefId, DefWithBodyId, HasModule, ModuleDefId,
    expr_store::ExpressionStore,
    hir::Expr,
    nameres::crate_def_map,
    resolver::{HasResolver, ValueNs},
};
use ra_ap_hir_ty::{
    InferenceResult, ParamEnvAndCrate,
    method_resolution::{CandidateId, lookup_impl_const},
    next_solver::{
        DbInterner, EarlyBinder, GenericArgs, TyKind, TypingMode, infer::DbInternerInferExt,
    },
};

use crate::{db::Db, ir::runtime::Runtime};

impl<'db> Runtime<'db> {
    /// Walks functions and referenced initializers from valid `rs` bodies.
    /// The same definition may be reached with several sets of substitutions.
    pub fn instances(self, db: &'db dyn Db) -> HashMap<DefWithBodyId, Vec<GenericArgs<'db>>> {
        let program = self.rs_program(db);
        let interner = DbInterner::new_with(db, program.root(db));
        let mut crates: HashSet<_> = program
            .modules_using_js(db)
            .iter()
            .map(|module| module.src(db).krate(db))
            .collect();
        if let Some(js) = program.js_macro_definition(db) {
            crates.remove(&js.module(db).krate(db));
        }
        let empty = GenericArgs::new_from_slice(&[]);
        let mut work = Vec::new();
        let mut instances = HashMap::<_, Vec<_>>::new();

        let implicit = |map: &ra_ap_hir_def::nameres::DefMap, work: &mut Vec<_>| {
            for (_, module) in map.modules() {
                for id in module.scope.impls() {
                    if Impl::from(id).trait_(db).is_none() {
                        continue;
                    }
                    for (_, item) in &id.impl_items(db).items {
                        if let AssocItemId::FunctionId(method) = *item {
                            work.push((DefWithBodyId::FunctionId(method), empty, 0));
                        }
                    }
                }
            }
        };

        for site in self
            .rs_macros(db)
            .iter()
            .filter(|site| site.is_compilable(db))
        {
            let probe = site.output_probe(db);
            let modules = crate_def_map(db, probe);
            for item in modules.modules[modules.root].scope.declarations() {
                if let ModuleDefId::FunctionId(id) = item {
                    work.push((DefWithBodyId::FunctionId(id), empty, 0));
                }
            }
        }

        if work.is_empty() {
            return instances;
        }
        for &krate in &crates {
            implicit(crate_def_map(db, krate.into()), &mut work);
        }
        crates.extend(
            work.iter()
                .map(|(owner, _, _)| Crate::from(owner.krate(db))),
        );

        while let Some((owner, args, depth)) = work.pop() {
            // Unbounded polymorphic recursion must not hang analysis of
            // an incomplete program. Still follow the unspecialized edge.
            let args = if depth > 64 { empty } else { args };
            let seen = instances.entry(owner).or_default();
            if seen.contains(&args) {
                continue;
            }

            let (body, _) = ExpressionStore::with_source_map(db, owner.into());
            if seen.is_empty() {
                for (_, block) in body.blocks(db) {
                    implicit(block, &mut work);
                }
            }
            seen.push(args);

            let inference = InferenceResult::of(db, owner);
            let env = ParamEnvAndCrate {
                krate: program.root(db),
                param_env: db.trait_environment(owner.generic_def(db)),
            };

            let instantiate = |params: GenericArgs<'db>| {
                if args.is_empty() {
                    params
                } else {
                    EarlyBinder::bind(params)
                        .instantiate(interner, args)
                        .skip_norm_wip()
                }
            };
            let mut resolver = owner.resolver(db);

            for (expr, node) in body.exprs() {
                let callee = match inference.expr_ty(expr).inner().internee {
                    TyKind::FnDef(def, params) => match def.0 {
                        CallableDefId::FunctionId(id) => Some((id, params)),
                        _ => None,
                    },
                    _ => None,
                };
                for (callee, params) in callee.into_iter().chain(inference.method_resolution(expr))
                {
                    if !crates.contains(&Crate::from(callee.krate(db))) {
                        continue;
                    }

                    let (resolved, params) =
                        db.lookup_impl_method(env, callee, instantiate(params));
                    if let Some(target) = resolved.left()
                        && Function::from(target).has_body(db)
                    {
                        work.push((DefWithBodyId::FunctionId(target), params, depth + 1));
                    }
                }

                let Expr::Path(path) = node else { continue };
                let (target, params) = match inference.assoc_resolutions_for_expr(expr) {
                    Some((CandidateId::ConstId(id), params)) => {
                        let infcx = interner.infer_ctxt().build(TypingMode::PostAnalysis);
                        let (id, params) =
                            lookup_impl_const(&infcx, env.param_env, id, instantiate(params));
                        (DefWithBodyId::ConstId(id), params)
                    }
                    Some((CandidateId::FunctionId(_), _)) => continue,
                    None => {
                        let guard = resolver.update_to_inner_scope(db, owner, expr);
                        let value = resolver.resolve_path_in_value_ns_fully(
                            db,
                            path,
                            body.expr_path_hygiene(expr),
                        );
                        resolver.reset_to_guard(guard);

                        match value {
                            Some(ValueNs::StaticId(id)) => (DefWithBodyId::StaticId(id), empty),
                            Some(ValueNs::ConstId(id)) => (DefWithBodyId::ConstId(id), empty),
                            _ => continue,
                        }
                    }
                };
                if crates.contains(&Crate::from(target.krate(db))) {
                    work.push((target, params, depth + 1));
                }
            }
        }

        instances
    }
}
