//! The three readings of a Python module's public surface: its `__all__`,
//! its public module-level bindings, and the one of them a caller names.

use std::path::Path;

use super::{parse, string_literal, text, walk, SurfaceError, SurfaceRefusal};

/// The names in a Python module's `__all__`.
pub fn python_all(path: &Path) -> Result<Vec<String>, SurfaceError> {
    let (source, tree) = parse(path)?;
    let mut surface = None;
    for node in walk(tree.root_node()) {
        if node.kind() == "identifier" && text(node, &source) == "__all__" {
            let is_assignment_target = node.parent().is_some_and(|parent| {
                parent.kind() == "assignment" && parent.child_by_field_name("left") == Some(node)
            });
            if !is_assignment_target {
                return Err(SurfaceError::new(SurfaceRefusal::AllReferenced, format!(
                    "{}: __all__ is referenced outside a literal assignment; mutation, deletion or aliasing requires a product-extracted surface",
                    path.display()
                )));
            }
        }
        if !matches!(node.kind(), "assignment" | "augmented_assignment") {
            continue;
        }
        let Some(left) = node.child_by_field_name("left") else {
            continue;
        };
        if left.kind() != "identifier" || text(left, &source) != "__all__" {
            continue;
        }
        let direct_module_assignment = node
            .parent()
            .filter(|parent| parent.kind() == "expression_statement")
            .and_then(|parent| parent.parent())
            .is_some_and(|parent| parent.kind() == "module");
        if node.kind() != "assignment" || !direct_module_assignment {
            return Err(SurfaceError::new(SurfaceRefusal::AllNotDirect, format!(
                "{}: __all__ must be a direct module-level literal assignment; conditional or augmented assignments require a product-extracted surface",
                path.display()
            )));
        }
        let value = node.child_by_field_name("right");
        let Some(value) = value
            .filter(|value| matches!(value.kind(), "list" | "tuple" | "set" | "expression_list"))
        else {
            return Err(SurfaceError::new(SurfaceRefusal::AllNotLiteral, format!(
                "{}: __all__ is not a literal list, tuple or set, so its contents cannot be read \
                 without executing the module",
                path.display()
            )));
        };
        let mut names = Vec::new();
        let mut cursor = value.walk();
        for element in value.named_children(&mut cursor) {
            if element.kind() == "comment" {
                continue;
            }
            let name = string_literal(element, &source).ok_or_else(|| {
                SurfaceError::new(SurfaceRefusal::EntryNotString, format!(
                    "{}: __all__ contains {}, which is not a string literal; write each public name as a plain string such as \"name\", with no b, f or t prefix, interpolation or escape",
                    path.display(),
                    text(element, &source)
                ))
            })?;
            names.push(name);
        }
        surface = Some(names);
    }
    surface.ok_or_else(|| {
        SurfaceError::new(SurfaceRefusal::AllMissing, format!(
            "{}: no __all__ found. A package without one has no declared public surface, so a \
         release cannot be classified from it — declare __all__, or supply a surface the \
         product extracts itself",
            path.display()
        ))
    })
}

/// Public names a module binds, for packages that have not declared `__all__`:
/// module-level definitions, assignments and `from … import` re-exports whose
/// names do not begin with an underscore. A plain `import os` is skipped, so
/// rearranging imports does not read as an added or removed promise.
pub fn python_declared(path: &Path) -> Result<Vec<String>, SurfaceError> {
    let (source, tree) = parse(path)?;
    let mut names: Vec<String> = Vec::new();
    let mut keep = |name: &str| {
        if !name.starts_with('_') && !names.iter().any(|kept| kept == name) {
            names.push(name.to_string());
        }
    };
    let root = tree.root_node();
    let mut cursor = root.walk();
    for statement in root.named_children(&mut cursor) {
        let statement = match statement.kind() {
            "decorated_definition" => match statement.child_by_field_name("definition") {
                Some(definition) => definition,
                None => continue,
            },
            _ => statement,
        };
        match statement.kind() {
            "function_definition" | "class_definition" => {
                if let Some(name) = statement.child_by_field_name("name") {
                    keep(text(name, &source));
                }
            }
            "expression_statement" => {
                let mut inner = statement.walk();
                for expression in statement.named_children(&mut inner) {
                    let mut assignment = Some(expression);
                    while let Some(node) = assignment.filter(|node| node.kind() == "assignment") {
                        if let Some(left) = node.child_by_field_name("left") {
                            if left.kind() == "identifier" {
                                keep(text(left, &source));
                            }
                        }
                        assignment = node.child_by_field_name("right");
                    }
                }
            }
            "import_from_statement" => {
                let mut inner = statement.walk();
                for imported in statement.children_by_field_name("name", &mut inner) {
                    match imported.kind() {
                        "aliased_import" => {
                            if let Some(alias) = imported.child_by_field_name("alias") {
                                keep(text(alias, &source));
                            }
                        }
                        _ => keep(text(imported, &source)),
                    }
                }
            }
            _ => {}
        }
    }
    if names.is_empty() {
        return Err(SurfaceError::new(SurfaceRefusal::NoPublicNames, format!(
            "{}: no public names found, with or without __all__: every module-level definition, assignment and re-export begins with an underscore or is a plain import; declare __all__, or point at the module that holds the package's public names",
            path.display()
        )));
    }
    Ok(names)
}

/// The surface the caller names: the module's `__all__`, or with
/// `module_bindings` its public module-level bindings. Never one after the
/// other: a tree without `__all__` is refused rather than read by another
/// rule than the tree it is compared with.
pub fn python_surface(path: &Path, module_bindings: bool) -> Result<Vec<String>, SurfaceError> {
    if module_bindings {
        return python_declared(path);
    }
    python_all(path).map_err(|error| SurfaceError {
        message: format!(
            "{error}; name the module bindings as the surface with --module-bindings if that is what the package promises"
        ),
        ..error
    })
}
