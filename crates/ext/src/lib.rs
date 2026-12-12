//! Conversions implemented using the public `rustier_js` API.

#![feature(min_specialization)]

pub mod convert;
pub use convert::{FromJs, ToJs};

#[doc(hidden)]
pub mod __private {
    pub use crate::convert::derive::{
        array, check_length, check_object, own_field, put, read_field, read_handle, write_handle,
    };
}
