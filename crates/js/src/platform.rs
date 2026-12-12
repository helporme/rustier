//! Platform-specific extensions to [`JsEnv`](crate::JsEnv) and
//! [`JsValue`](crate::JsValue).
//!
//! The `node` module is available on native targets and the `wasm` module
//! on WebAssembly targets. Import the corresponding extension trait to use
//! a method in this module.
//!
//! Raw handles belong to the environment or WebAssembly instance that
//! created them. They cannot be exchanged between instances.

#[cfg(not(target_family = "wasm"))]
pub mod node;
#[cfg(target_family = "wasm")]
pub mod wasm;

mod sealed {
    pub trait Sealed {}
    impl Sealed for crate::JsEnv {}
    impl Sealed for crate::JsValue {}
}
