#![recursion_limit = "512"]

pub mod codegen;
pub mod db;
pub mod diag;
pub mod ir;

#[cfg(test)]
extern crate self as rustier_compiler;

#[cfg(test)]
mod test_common;
