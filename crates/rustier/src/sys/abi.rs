#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub use node::*;
#[cfg(target_family = "wasm")]
pub use wasm::*;

use crate::{JsEnv, JsValue};

pub fn i128(env: JsEnv, value: i128) -> JsValue {
    JsValue {
        inner: super::js::JsValue::i128(env.inner, value),
    }
}

pub fn u128(env: JsEnv, value: u128) -> JsValue {
    JsValue {
        inner: super::js::JsValue::u128(env.inner, value),
    }
}

#[derive(Debug)]
pub enum TransportError {
    Static(&'static str),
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
