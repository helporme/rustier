use ra_ap_hir::{Adt, AsAssocItem, Crate, Function, Module};
use ra_ap_hir_def::{
    DefWithBodyId, HasModule,
    builtin_type::{BuiltinInt, BuiltinType},
};
use ra_ap_hir_ty::next_solver::{ConstKind, GenericArgs, Ty, TyKind, ValTreeKind};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::classify_type;
use crate::{
    db::Db,
    ir::{
        rs::{JsMacroSrc, RsProgram},
        runtime::{BigIntType, JsMacro, RsType, Runtime},
    },
};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, salsa::Update)]
pub enum Repr {
    Scalar(&'static str),
    Object(Vec<(String, Repr)>),
    Positional(Vec<(String, Repr)>),
    Tagged(String, Vec<(String, Repr)>),
    UnitEnum(String, Vec<String>),
    Tuple(Vec<Repr>),
    Array(Box<Repr>, usize),
    Vec(Box<Repr>),
    Option(Box<Repr>),
    Map(Box<Repr>, Box<Repr>),
    Set(Box<Repr>),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, salsa::Update)]
pub struct Signature {
    pub inputs: Vec<Repr>,
    pub output: Repr,
}

#[derive(Clone, Default, PartialEq, Eq, salsa::Update)]
pub struct Imports<'db> {
    pub bindings: Vec<JsMacro<'db>>,
    pub signatures: HashMap<JsMacro<'db>, BTreeSet<Signature>>,
}

fn repr_name(args: GenericArgs<'_>) -> Option<String> {
    let ConstKind::Value(name) = args.consts().next()?.inner().internee else {
        return None;
    };
    let ValTreeKind::Branch(bytes) = name.value.inner() else {
        return None;
    };
    let bytes = bytes
        .iter()
        .map(|b| {
            let ConstKind::Value(value) = b.inner().internee else {
                return None;
            };
            Some(value.try_to_leaf()?.to_u8())
        })
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

impl Repr {
    pub(super) fn resolve(
        db: &dyn Db,
        program: RsProgram,
        ty: Ty<'_>,
        module: Module,
    ) -> Option<Self> {
        let resolve = |ty| Self::resolve(db, program, ty, module);
        let scalar = match classify_type(db, program, ty) {
            RsType::U8 => "u8",
            RsType::I8 => "i8",
            RsType::U16 => "u16",
            RsType::I16 => "i16",
            RsType::U32 => "u32",
            RsType::I32 => "i32",
            RsType::F32 => "f32",
            RsType::F64 => "f64",
            RsType::Bool => "bool",
            RsType::String => "String",
            RsType::BigInt(kind) => match kind {
                BigIntType::Usize => "usize",
                BigIntType::U64 => "u64",
                BigIntType::I64 => "i64",
                BigIntType::U128 => "u128",
                BigIntType::I128 => "i128",
            },
            _ if ty.as_builtin() == Some(BuiltinType::Int(BuiltinInt::Isize)) => "isize",
            _ if ty.as_builtin() == Some(BuiltinType::Char) => "char",
            RsType::Void => "()",
            RsType::JsValue if program.is_js_value(db, ty) => "JsValue",
            RsType::JsRef => "JsValue",
            RsType::JsValue if matches!(ty.inner().internee, TyKind::Str) => "String",
            _ => {
                if let Some(tuple) = ty.as_tuple() {
                    let fields = tuple.iter().map(resolve).collect::<Option<_>>()?;
                    return Some(Self::Tuple(fields));
                }
                if let TyKind::Array(item, len) = ty.inner().internee {
                    let ConstKind::Value(value) = len.inner().internee else {
                        return None;
                    };
                    let len = usize::try_from(value.try_to_leaf()?.to_uint_unchecked()).ok()?;
                    return Some(Self::Array(Box::new(resolve(item)?), len));
                }
                let (id, args) = ty.as_adt()?;
                let adt = Adt::from(id);
                if adt.module(db) == module && adt.name(db).as_str() == "BackRef" {
                    return Some(Self::Scalar("Self"));
                }
                let inner = args.types().next()?;
                if adt.module(db).krate(db).is_builtin(db) {
                    let container = match adt.name(db).as_str() {
                        "Vec" => Self::Vec,
                        "Option" => Self::Option,
                        _ => return None,
                    };
                    return Some(container(Box::new(resolve(inner)?)));
                }
                if adt.module(db) != module {
                    return None;
                }

                let product = match adt.name(db).as_str() {
                    "Map" => {
                        return Some(Self::Map(
                            Box::new(resolve(inner)?),
                            Box::new(resolve(args.types().nth(1)?)?),
                        ));
                    }
                    "Set" => return Some(Self::Set(Box::new(resolve(inner)?))),
                    kind @ ("Tagged" | "UnitEnum") => {
                        let tag = repr_name(args)?;
                        let mut variants = Vec::new();
                        let mut tail = inner;
                        loop {
                            let (id, args) = tail.as_adt()?;
                            let adt = Adt::from(id);
                            if adt.module(db) != module {
                                return None;
                            }
                            match adt.name(db).as_str() {
                                "End" => break,
                                "Variant" => {
                                    let mut types = args.types();
                                    let fields = resolve(types.next()?)?;
                                    variants.push((repr_name(args)?, fields));
                                    tail = types.next()?;
                                }
                                _ => return None,
                            }
                        }

                        if kind == "UnitEnum" {
                            let names = variants.into_iter().map(|(name, _)| name).collect();
                            return Some(Self::UnitEnum(tag, names));
                        }

                        return Some(Self::Tagged(tag, variants));
                    }
                    "Object" => Self::Object,
                    "Positional" => Self::Positional,
                    _ => return None,
                };
                let mut fields = Vec::new();
                let mut tail = inner;
                let mut chunks = Vec::new();
                while let Some((id, args)) = tail.as_adt() {
                    let more = Adt::from(id);
                    if more.module(db) != module || more.name(db).as_str() != "More" {
                        return None;
                    }
                    let mut types = args.types();
                    chunks.push(types.next()?.as_tuple()?);
                    tail = types.next()?;
                }
                chunks.push(tail.as_tuple()?);
                for item in chunks.into_iter().flat_map(|chunk| chunk.iter()) {
                    let (id, args) = item.as_adt()?;
                    let field = Adt::from(id);
                    if field.module(db) != module || field.name(db).as_str() != "Field" {
                        return None;
                    }
                    fields.push((repr_name(args)?, resolve(args.types().next()?)?));
                }
                return Some(product(fields));
            }
        };
        Some(Self::Scalar(scalar))
    }
}

#[salsa::tracked]
impl<'db> Runtime<'db> {
    #[salsa::tracked(returns(ref))]
    pub fn imports(self, db: &'db dyn Db) -> Imports<'db> {
        let instances = self.instances(db);
        if instances.is_empty() {
            return Imports::default();
        }
        let program = self.rs_program(db);
        let symbols = program.js_symbols(db);
        let mut signatures = HashMap::<_, BTreeSet<_>>::new();
        let runtime = symbols.mac.map(|mac| mac.module(db).krate(db));
        let mut bindings = BTreeMap::new();
        let unspecialized = [GenericArgs::new_from_slice(&[])];
        for &site in self.js_macro_sources(db) {
            let owner = site.body(db);
            let args = if let Some(args) = instances.get(&owner) {
                args.as_slice()
            } else if Some(Crate::from(owner.krate(db))) == runtime
                || matches!(owner, DefWithBodyId::FunctionId(id) if Function::from(id)
                    .as_assoc_item(db)
                    .is_some_and(|item| item.container_or_implemented_trait(db).is_some()))
            {
                &unspecialized
            } else {
                continue;
            };
            let Some(mac) = self.lower_js(db, site) else {
                continue;
            };
            bindings.insert(mac.symbol(db), mac);
            if matches!(owner, DefWithBodyId::FunctionId(id) if Some(Function::from(id)) == symbols.adapter)
            {
                for site in self
                    .rs_macros(db)
                    .iter()
                    .filter(|site| site.is_compilable(db))
                {
                    let plan = site.conversions(db);
                    for repr in plan.inputs.values() {
                        signatures.entry(mac).or_default().insert(Signature {
                            inputs: vec![Repr::Scalar("JsValue")],
                            output: repr.clone(),
                        });
                    }
                    if let Some(repr) = &plan.output {
                        signatures.entry(mac).or_default().insert(Signature {
                            inputs: vec![repr.clone()],
                            output: Repr::Scalar("JsValue"),
                        });
                    }
                }
            }
            for &args in args {
                let Some((inputs, output)) = site.js_reprs(db, program, args) else {
                    continue;
                };
                let resolve = |ty| Repr::resolve(db, program, ty, symbols.repr?);
                if let Some(inputs) = inputs.into_iter().map(resolve).collect::<Option<Vec<_>>>()
                    && let Some(output) = resolve(output)
                {
                    signatures
                        .entry(mac)
                        .or_default()
                        .insert(Signature { inputs, output });
                }
            }
        }

        Imports {
            bindings: bindings.into_values().collect(),
            signatures,
        }
    }

    /// Lowers a source occurrence to its shared JS implementation.
    #[salsa::tracked]
    pub fn lower_js(self, db: &'db dyn Db, src: JsMacroSrc<'db>) -> Option<JsMacro<'db>> {
        let parsed = src.parse(db)?;
        let output = parsed.output_kind(None);
        Some(JsMacro::new(db, parsed.body, parsed.inputs.len(), output))
    }
}

#[salsa::tracked]
impl<'db> JsMacro<'db> {
    /// Whether the JavaScript body returns a value, excluding returns in nested functions.
    #[salsa::tracked]
    pub fn ret_type(self, db: &'db dyn Db) -> RsType {
        if rustier_js_syntax::returns_value(self.body(db)) {
            RsType::JsValue
        } else {
            RsType::Void
        }
    }
}
