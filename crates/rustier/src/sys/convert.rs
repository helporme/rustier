mod common;
#[cfg(not(target_family = "wasm"))]
mod node;
#[cfg(target_family = "wasm")]
mod wasm;

#[cfg(not(target_family = "wasm"))]
pub(crate) use node::{read_numbers, write_numbers};
#[cfg(target_family = "wasm")]
pub(crate) use wasm::{read_numbers, write_numbers};

// Bound the initial allocation even for huge sparse arrays.
const CHUNK_BYTES: usize = 64 * 1024;
