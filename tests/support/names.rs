//! The names the tests read instead of writing them. wisent-names.json at the
//! top of this repository names the product whose catalog record claims the
//! repository, not the program built here, and no catalog record names this
//! program, so its names are written here, once for every suite.
//! Each name is a macro expanding to its string literal, so a test embeds it
//! with `concat!(own_program!(), "…")` where a constant text needs it.

/// The program's id: the functionality every refusal's envelope names, alone
/// or before the dot of one of its layers.
#[macro_export]
macro_rules! own_id { () => { "autoversion" }; }
/// The program a person runs, as its usage and every refusal write it.
#[macro_export]
macro_rules! own_program { () => { "autoversion" }; }
/// The built program under test, as the build links it for the tests.
#[macro_export]
macro_rules! own_bin { () => { env!("CARGO_BIN_EXE_autoversion") }; }
