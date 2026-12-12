//! Opt-in, target-specific extensions to the portable API.

#[cfg(not(target_family = "wasm"))]
pub mod node;
#[cfg(target_family = "wasm")]
pub mod wasm;

mod sealed {
    pub trait Sealed {}
    impl Sealed for crate::JsEnv {}
    impl Sealed for crate::JsValue {}
}
