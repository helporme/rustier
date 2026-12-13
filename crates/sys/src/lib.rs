//! Low-level bindings to the JavaScript runtime used by Rustier.
//!
//! [`JsEnv`] identifies an environment and [`JsValue`] keeps a value in
//! that environment alive. [`JsBuffer`] describes a region of storage
//! shared with a typed array. The [`abi`] module provides the entry points
//! used by generated code to exchange these handles with JavaScript.
//!
//! # Platform-specific behavior
//!
//! On Node.js, a local `napi_value` is valid only in its handle scope.
//! A `JsValue` holds a strong reference that outlives that scope, but not
//! the environment. Operations that require a successful Node-API call
//! can panic if the environment cannot perform it.
//!
//! On WebAssembly, each `JsValue` owns a slot in the current instance's
//! value table. Dropping the handle releases the slot, not necessarily
//! the JavaScript object. A slot index is not an object identifier.

pub mod abi;
pub mod buffer;
#[cfg(target_family = "wasm")]
mod imports;
pub mod js;
#[cfg(not(target_family = "wasm"))]
mod node;

pub use buffer::{JsBuffer, JsBufferElement, JsBufferKind};
pub use js::{JsEnv, JsHandleError, JsValue, JsValueType};
