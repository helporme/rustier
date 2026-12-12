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

/// Copies the indexed properties of `input` in `range` into a new vector.
///
/// Indices are read in increasing order, excluding `range.end`. This
/// function does not read `input.length` or require `input` to be an array.
/// Reading an index may invoke a JavaScript getter.
///
/// `i64` and `u64` require bigints. All other element types require numbers.
/// Integers must be in range and have no fractional part. Values of type
/// `f32` are rounded to the nearest representable value.
///
/// # Errors
///
/// Returns an error if a property access throws, an element has the wrong
/// type or is out of range, a finite number overflows `f32`, or the runtime
/// cannot allocate the required storage. No later indices are read.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsCallError, JsEnv, js};
/// # use rustier_js as rustier;
/// use rustier::buffer::read_array;
///
/// # fn example(env: JsEnv) -> Result<(), JsCallError> {
/// let values = js!(return [10, 20, 30, "end"]).at(env)?;
/// assert_eq!(read_array::<u8>(&values, 1..3)?, [20, 30]);
/// assert!(read_array::<u8>(&values, 1..4).is_err());
/// # Ok(()) }
/// ```
pub fn read_array<T: JsBufferElement>(
    input: &JsValue,
    range: Range<u32>,
) -> Result<Vec<T>, JsCallError> {
    read_numbers(input, range.start, range.len())
}

/// Creates an ordinary JavaScript array containing the elements of `values`.
///
/// Elements of type `i64` or `u64` become bigints. Other elements become
/// numbers. The array does not share storage with the Rust collection.
/// To share storage with a typed array, use [`ToJsBuffer`](super::ToJsBuffer)
/// instead.
///
/// # Errors
///
/// Returns an error if the length exceeds [`u32::MAX`], the runtime cannot
/// create a temporary buffer, or the JavaScript call fails.
///
/// # Examples
///
/// ```
/// # use rustier_js::{JsCallError, JsEnv, js};
/// # use rustier_js as rustier;
/// use rustier::buffer::write_array;
///
/// # fn example(env: JsEnv) -> Result<(), JsCallError> {
/// let array = write_array(env, vec![1_u8, 2, 3])?;
/// let is_array = js!(return Array.isArray(@{array})).at(env)?;
/// assert_eq!(is_array.as_bool(), Some(true));
/// # Ok(()) }
/// ```
pub fn write_array<T: JsBufferElement + 'static>(
    env: JsEnv,
    values: impl AsRef<[T]> + Into<Allocation<T>>,
) -> Result<JsValue, JsCallError> {
    write_numbers(values, env)
}

// Bound the initial allocation even for huge sparse arrays.
const CHUNK_BYTES: usize = 64 * 1024;
