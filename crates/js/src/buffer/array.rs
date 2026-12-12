mod common;
#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
use node::{read_numbers, write_numbers};
#[cfg(target_family = "wasm")]
use wasm::{read_numbers, write_numbers};

use super::{Allocation, JsBufferElement};
use crate::{JsCallError, JsEnv, JsValue};
use std::ops::Range;

/// Reads a range of indexed JS properties in order, stopping at the first
/// invalid element. The caller chooses the range; no length getter is invoked.
pub fn read_array<T: JsBufferElement>(
    input: &JsValue,
    range: Range<u32>,
) -> Result<Vec<T>, JsCallError> {
    read_numbers(input, range.start, range.len())
}

/// Consumes numeric storage to construct a plain JavaScript array.
pub fn write_array<T: JsBufferElement + 'static>(
    env: JsEnv,
    values: impl AsRef<[T]> + Into<Allocation<T>>,
) -> Result<JsValue, JsCallError> {
    write_numbers(values, env)
}

// Bound the initial allocation even for huge sparse arrays.
const CHUNK_BYTES: usize = 64 * 1024;
