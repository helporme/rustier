#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
use node::{read_numbers, write_numbers};
#[cfg(target_family = "wasm")]
use wasm::{read_numbers, write_numbers};

use crate::{Allocation, JsBufferElement, JsEnv, JsError, JsRef, JsValue};
use std::ops::Range;

/// Copies a range of numbers or bigints from `input` into a new vector.
///
/// This works with arrays, typed arrays and other objects with indexed
/// properties. Indices are read in increasing order, excluding `range.end`.
/// Reading an index may invoke a getter. The range is not clipped to
/// `input.length`.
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
/// # use rustier_js::{JsError, JsEnv, js};
/// # use rustier_js as rustier;
/// use rustier::utils::array::read_array;
///
/// # fn example(env: JsEnv) -> Result<(), JsError> {
/// let values = js!(return new Uint16Array([10, 20, 30, 300])).at(env)?;
/// assert_eq!(values.with_value(|v| read_array::<u8>(&v, 1..3))?, [20, 30]);
/// assert!(values.with_value(|v| read_array::<u8>(&v, 1..4)).is_err());
/// # Ok(()) }
/// ```
pub fn read_array<T: JsBufferElement>(
    input: &JsValue<'_>,
    range: Range<u32>,
) -> Result<Vec<T>, JsError> {
    read_numbers(input, range.start, range.len())
}

/// Creates an ordinary JavaScript array containing the elements of `values`.
///
/// Elements of type `i64` or `u64` become bigints. Other elements become
/// numbers. The array does not share storage with the Rust collection.
/// To share storage with a typed array, use [`ToJsBuffer`](crate::ToJsBuffer)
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
/// # use rustier_js::{JsError, JsEnv, js};
/// # use rustier_js as rustier;
/// use rustier::utils::array::write_array;
///
/// # fn example(env: JsEnv) -> Result<(), JsError> {
/// let array = write_array(env, vec![1_u8, 2, 3])?;
/// let is_array = js!(return Array.isArray(@{array})).at(env)?;
/// assert_eq!(is_array.as_bool(), Some(true));
/// # Ok(()) }
/// ```
pub fn write_array<T: JsBufferElement + crate::Js + 'static>(
    env: JsEnv,
    values: impl AsRef<[T]> + Into<Allocation<T>>,
) -> Result<JsRef, JsError> {
    write_numbers(values, env)
}

// Bound the initial allocation even for huge sparse arrays.
const CHUNK_BYTES: usize = 64 * 1024;
