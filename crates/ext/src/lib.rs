//! Conversions between Rust data and JavaScript values.
//!
//! [`ToJs`] converts a Rust value into a [`rustier_js::JsValue`]. [`FromJs`]
//! performs the reverse conversion. See [`convert`] for the representations
//! of the built-in types and collections.
//!
//! The `rustier` crate reexports both traits together with derive macros
//! for structs and enums.

#![feature(min_specialization)]

pub mod convert;
pub use convert::{FromJs, ToJs};

#[doc(hidden)]
pub mod __private {
    pub use crate::convert::derive::{
        array, check_length, check_object, object, own_field, put, read_field, read_handle,
        write_handle,
    };
}
