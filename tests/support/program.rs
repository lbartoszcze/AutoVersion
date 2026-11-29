//! The one place AutoVersion's tests take its program's name from.
//!
//! AutoVersion is a library of the authority's (wisent-names.json names the
//! authority as `own`), and its command line is a program of its own, which
//! the catalog names by the library's kind and no names template renders, so
//! this module is written by hand and is no `names.rs` the product's name
//! sync writes. A test reaches the program and writes its name only through
//! here: the root of each test target includes this file once (`#[path =
//! "../support/program.rs"] mod names;`), reads `crate::names::PROGRAM` at
//! run time, `crate::own_program!()` where the compiler joins literals
//! (`concat!`), and `crate::own_bin!()` for the built program's path. A
//! rename of the program changes this file and reaches every test.
#![allow(dead_code, unused_macros)]

/// The program's name, as every command line writes it.
pub const PROGRAM: &str = crate::own_program!();

/// [`PROGRAM`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_program {
    () => {
        "autoversion"
    };
}

/// The path of the program this test target was built with.
#[macro_export]
macro_rules! own_bin {
    () => {
        env!("CARGO_BIN_EXE_autoversion")
    };
}
