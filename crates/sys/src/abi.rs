//! Passing values and errors between Rust and JavaScript.
//!
//! On Node.js, generated callbacks receive a `napi_env` and local handles.
//! On WebAssembly, calls exchange indices into the instance's value table.
//! Only the functions for the current target are available.

#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub use node::*;
#[cfg(target_family = "wasm")]
pub use wasm::*;

/// A message to report to JavaScript as a `RustError`.
///
/// # Examples
///
/// ```
/// use rustier_sys::abi::TransportError;
///
/// let error = TransportError::Static("missing argument");
/// assert_eq!(error.as_ref(), "missing argument");
/// ```
#[derive(Debug)]
pub enum TransportError {
    /// A message that can be borrowed for the duration of the program.
    Static(&'static str),
    /// An owned message, such as the result of [`format!`].
    Dynamic(String),
}

impl AsRef<str> for TransportError {
    fn as_ref(&self) -> &str {
        match self {
            Self::Static(message) => message,
            Self::Dynamic(message) => message,
        }
    }
}
