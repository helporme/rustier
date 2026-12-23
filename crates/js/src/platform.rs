//! Platform-specific extensions to [`JsEnv`](crate::JsEnv) and
//! [`JsValue`](crate::JsValue).
//!
//! Use these traits when another API expects a raw handle. For ordinary
//! JavaScript calls, use [`js!`](crate::js!) instead.
//!
//! * On native targets, import `platform::node::JsEnvExt` or
//!   `platform::node::JsValueExt` to work with Node-API.
//! * On WebAssembly, import `platform::wasm::JsValueExt` to get a value's
//!   index in the current instance.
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
