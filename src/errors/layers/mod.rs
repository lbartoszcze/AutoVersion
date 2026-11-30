//! The layers the commands run, each declared as its own operation: the
//! surface document `decide` reads (`autoversion.document`), the Python
//! surface reader (`autoversion.python`) and the rule itself
//! (`autoversion.rule`).

pub mod document;
pub mod python;
pub mod rule;
