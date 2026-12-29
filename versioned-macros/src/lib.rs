//! Procedural macros for the `serde-evolve` crate.
//!
//! This crate provides the `Versioned` derive macro for generating versioned type
//! conversions and serialization/deserialization implementations.

// Triggered by the code `darling` generates.
#![allow(clippy::option_if_let_else, clippy::needless_continue)]

mod emit;
mod parse;
mod validate;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

/// Derive macro for versioned data structures. Works on structs and enums.
///
/// See the `serde-evolve` crate documentation for usage examples.
#[proc_macro_derive(Versioned, attributes(versioned))]
pub fn derive_versioned(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match parse::parse_input(&input) {
        Ok(parsed) => match validate::validate(parsed) {
            Ok(validated) => emit::generate(&validated).into(),
            Err(err) => err.to_compile_error().into(),
        },
        Err(err) => err.write_errors().into(),
    }
}
