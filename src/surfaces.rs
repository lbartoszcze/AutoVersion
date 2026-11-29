//! Surface extractors for language conventions, not for products.
//!
//! The rule takes a set of public names and does not care where they came from.
//! A convention every project in a language shares — `__all__` in a Python
//! package — is read here once, so no repository writes the same syntax walk.
//! Where a product keeps its files, what it calls its entry point, and which of
//! its modules are public is product knowledge and stays with the product.
//!
//! Sources are parsed, never imported: importing a package to learn its names
//! runs its side effects and needs its dependencies, which a release decision
//! should not.

use std::fmt;
use std::path::Path;

use tree_sitter::{Node, Parser, Tree};

mod python;

pub use python::{python_all, python_declared, python_surface};

/// Which reading of the surface was refused: the stable name a caller tells
/// the refusals apart by, as [`crate::RuleError::refusal`] does for the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceRefusal {
    /// The file could not be read.
    Unreadable,
    /// The file is not parseable Python.
    Unparseable,
    /// `__all__` is mutated, deleted or aliased.
    AllReferenced,
    /// `__all__` is assigned conditionally or augmented.
    AllNotDirect,
    /// `__all__` is not a literal list, tuple or set.
    AllNotLiteral,
    /// An entry of `__all__` is not a plain string literal.
    EntryNotString,
    /// The module declares no `__all__`.
    AllMissing,
    /// The module binds no public name.
    NoPublicNames,
}

/// The surface could not be read from where the caller pointed: which
/// reading was refused, and the sentence that says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceError {
    pub refusal: SurfaceRefusal,
    pub message: String,
}

impl SurfaceError {
    fn new(refusal: SurfaceRefusal, message: String) -> Self {
        Self { refusal, message }
    }
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SurfaceError {}

fn parse(path: &Path) -> Result<(String, Tree), SurfaceError> {
    let source = std::fs::read_to_string(path)
        .map_err(|error| SurfaceError::new(SurfaceRefusal::Unreadable, format!("{}: {error}", path.display())))?;
    // The grammar is compiled in, and pakiety.json plans it at the tree-sitter
    // runtime whose ABI range holds it, so loading it fails for no input; a
    // parser with a language, no timeout and no cancellation always returns a
    // tree. Neither is a refusal a caller could act on, and every surface this
    // binary reads passes through both.
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter::python::LANGUAGE.into())
        .expect("the compiled-in Python grammar matches the pinned tree-sitter ABI");
    let tree = parser
        .parse(&source, None)
        .expect("a parser with a language and no cancellation returns a tree");
    if tree.root_node().has_error() {
        return Err(SurfaceError::new(SurfaceRefusal::Unparseable, format!(
            "{}: not parseable Python, so its names cannot be read; correct the syntax error `python -m py_compile` reports for it",
            path.display()
        )));
    }
    Ok((source, tree))
}

fn text<'s>(node: Node, source: &'s str) -> &'s str {
    &source[node.byte_range()]
}

/// The value of a plain string literal: no prefix that makes it bytes or a
/// template, no interpolation, no escape to decode.
fn string_literal(node: Node, source: &str) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut value = String::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "string_start" => {
                let prefix = text(child, source)
                    .trim_end_matches(['"', '\''])
                    .to_ascii_lowercase();
                if prefix.contains('b') || prefix.contains('f') || prefix.contains('t') {
                    return None;
                }
            }
            "string_content" => {
                let mut inner = child.walk();
                if child.children(&mut inner).next().is_some() {
                    return None;
                }
                value.push_str(text(child, source));
            }
            "string_end" => {}
            _ => return None,
        }
    }
    Some(value)
}

/// Module-scope nodes, including definition-time expressions but not nested bodies.
fn walk(root: Node) -> Vec<Node> {
    let mut found = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if matches!(node.kind(), "parameters" | "lambda_parameters") {
            let mut cursor = node.walk();
            if cursor.goto_last_child() {
                loop {
                    let parameter = cursor.node();
                    // The grammar separates executed expressions from local bindings.
                    pending.extend(parameter.child_by_field_name("value"));
                    pending.extend(parameter.child_by_field_name("type"));
                    if !cursor.goto_previous_sibling() {
                        break;
                    }
                }
            }
            continue;
        }
        let excluded_body = if matches!(
            node.kind(),
            "function_definition" | "class_definition" | "lambda"
        ) {
            node.child_by_field_name("body")
        } else {
            None
        };
        found.push(node);
        let mut cursor = node.walk();
        if cursor.goto_last_child() {
            loop {
                let child = cursor.node();
                if Some(child) != excluded_body {
                    pending.push(child);
                }
                if !cursor.goto_previous_sibling() {
                    break;
                }
            }
        }
    }
    found
}
