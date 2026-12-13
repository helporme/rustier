use crate::{
    db::Db,
    ir::{
        rs::JsMacroSrc,
        runtime::{JsMacro, RsType, Runtime},
    },
};

#[salsa::tracked]
impl<'db> Runtime<'db> {
    /// Lowers a source occurrence to its shared JS implementation.
    #[salsa::tracked]
    pub fn lower_js(self, db: &'db dyn Db, src: JsMacroSrc<'db>) -> Option<JsMacro<'db>> {
        let parsed = src.parse(db)?;
        Some(JsMacro::new(db, parsed.body, parsed.inputs.len()))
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
