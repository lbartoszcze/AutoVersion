//! The whole catalogue held to the error standard, as `autoversion errors
//! check --root DIR` runs it: tests/errors/main.rs drives that command on
//! this checkout and on roots that break it. A cause names the real test
//! that provokes it: a function of that name in the file it names
//! (`fn name(`), under the root. A test no local state can provoke is listed,
//! with why, in `tests/untested-causes.json`, and the list is held to the
//! catalogue as well: an entry for a cause nobody declares, for a test
//! already written, or naming another test than the cause does is a problem,
//! so the list cannot hide a test that was promised and never written.

use std::path::Path;

use dane::Value;
use wisent_errors::{Operation, Warning};

use super::OPERATIONS;

/// Where the checkout lists the causes whose test cannot run locally.
pub const UNTESTED: &str = "tests/untested-causes.json";

/// One cause whose test needs a state no local run provokes, and what a
/// test of it needs: the real component a test lacks, or none when only
/// corrupted state, a hand edit, an OS or hardware fault or a defect of the
/// program reaches it (wisent-errors, docs/maintaining/layout-and-checks.md,
/// "Untested causes are debt").
#[derive(Debug)]
struct Untested {
    operation: String,
    cause: String,
    test: String,
    why: String,
    needs: Option<String>,
}

/// The register of the verification debt the checkout's list holds: how
/// many causes it lists, how many wait on a real component no test has yet
/// (`open`), and each such component with the causes waiting on it, the one
/// most waited on first.
pub fn debt(root: &Path) -> Value {
    let listed = untested(root, &mut Vec::new());
    let mut waiting: std::collections::BTreeMap<&str, Vec<String>> = std::collections::BTreeMap::new();
    for entry in &listed {
        if let Some(needs) = &entry.needs {
            waiting.entry(needs.as_str()).or_default().push(format!("{}.{}", entry.operation, entry.cause));
        }
    }
    let mut needs: Vec<(&str, Vec<String>)> = waiting.into_iter().collect();
    needs.sort_by(|one, other| other.1.len().cmp(&one.1.len()).then(one.0.cmp(other.0)));
    let open: usize = needs.iter().map(|(_, causes)| causes.len()).sum();
    dane::json!({
        "list": UNTESTED,
        "listed": listed.len(),
        "open": open,
        "needs": needs.iter().map(|(needs, causes)| dane::json!({"needs": needs, "causes": causes})).collect::<Vec<_>>(),
    })
}

/// Everything that keeps the catalogue from meeting the standard: each
/// declaration's own problems, the whole catalogue's (a functionality nothing
/// starts, one used but not listed), each cause or warning whose test is
/// neither written under `root` nor listed in its untested causes, and each
/// listed entry the catalogue does not back.
pub fn problems(root: &Path) -> Vec<String> {
    let mut problems = wisent_errors::catalogue_problems(OPERATIONS);
    let listed = untested(root, &mut problems);
    for operation in OPERATIONS {
        problems.extend(operation.problems());
        for cause in operation.causes {
            let entry = listed
                .iter()
                .find(|entry| entry.operation == operation.id && entry.cause == cause.id);
            if let Some(problem) = tested(root, &format!("{}.{}", operation.id, cause.id), cause.test, entry) {
                problems.push(problem);
            }
        }
        for warning in operation.warnings {
            if let Some(problem) = warned(root, operation, warning) {
                problems.push(problem);
            }
        }
    }
    for entry in &listed {
        let declared = OPERATIONS
            .iter()
            .any(|operation| operation.id == entry.operation && operation.cause(&entry.cause).is_some());
        if !declared {
            problems.push(format!(
                "{UNTESTED} lists {}.{}, which the catalogue does not declare; remove the entry",
                entry.operation, entry.cause
            ));
        }
    }
    problems
}

/// The untested causes the checkout lists; none when it keeps no list.
fn untested(root: &Path, problems: &mut Vec<String>) -> Vec<Untested> {
    let path = root.join(UNTESTED);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            problems.push(format!("{} cannot be read: {error}", path.display()));
            return Vec::new();
        }
    };
    let shape = || format!("{} is not a list of {{operation, cause, test, why, needs}}", path.display());
    let entries = match dane::from_str::<Value>(&text) {
        Ok(Value::Array(entries)) => entries,
        Ok(other) => {
            problems.push(format!("{}: it holds {other}", shape()));
            return Vec::new();
        }
        Err(error) => {
            problems.push(format!("{}: {error}", shape()));
            return Vec::new();
        }
    };
    let mut listed = Vec::new();
    for entry in entries {
        let shown = entry.to_string();
        // Each field is taken out of the entry as it is read, so a key left
        // over is one an entry does not hold: a misspelt key is refused, not
        // ignored.
        let Value::Object(mut rest) = entry else {
            problems.push(format!("{}: an entry is {shown}", shape()));
            continue;
        };
        let operation = taken_text(&mut rest, "operation");
        let cause = taken_text(&mut rest, "cause");
        let test = taken_text(&mut rest, "test");
        let why = taken_text(&mut rest, "why");
        // `needs` is required: the component a test lacks as text, or null.
        let needs = match rest.remove("needs") {
            Some(Value::Null) => Some(None),
            Some(Value::String(component)) if !component.trim().is_empty() => Some(Some(component)),
            _ => None,
        };
        match (operation, cause, test, why, needs, rest.is_empty()) {
            (Some(operation), Some(cause), Some(test), Some(why), Some(needs), true) => listed.push(Untested {
                operation,
                cause,
                test,
                why,
                needs,
            }),
            _ => problems.push(format!("{}: an entry is {shown}", shape())),
        }
    }
    listed
}

/// The text field `name` taken out of an entry; none when it is absent or not
/// text.
fn taken_text(rest: &mut dane::Map, name: &str) -> Option<String> {
    match rest.remove(name) {
        Some(Value::String(text)) => Some(text),
        _ => None,
    }
}

/// Whether the file at `path` declares the test function `name`.
fn written(path: &Path, name: &str) -> std::io::Result<bool> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.contains(&format!("fn {name}(")))
}

/// The problem with the test of the cause `id`, if it has one: written and
/// listed both, neither written nor listed, or listed under another test or
/// without why.
fn tested(root: &Path, id: &str, test: &str, entry: Option<&Untested>) -> Option<String> {
    let (file, name) = test.split_once("::")?;
    let path = root.join(file);
    let written = match written(&path, name) {
        Ok(written) => written,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Some(format!("cause {id}: its test file {} cannot be read: {error}", path.display())),
    };
    match entry {
        None if written => None,
        None => Some(format!(
            "cause {id}: {} declares no test function `{name}`, and {UNTESTED} does not list it; write the test, or list it with why no local state provokes it",
            path.display()
        )),
        Some(_) if written => Some(format!(
            "cause {id}: its test {test} is written, so {UNTESTED} must not list it; remove the entry"
        )),
        Some(entry) if entry.test != test => Some(format!(
            "cause {id}: {UNTESTED} lists test {}, but the cause names {test}",
            entry.test
        )),
        Some(entry) if entry.why.trim().is_empty() => Some(format!(
            "cause {id}: {UNTESTED} lists it without why no local state provokes it"
        )),
        Some(_) => None,
    }
}

/// The problem with `warning`'s test, if it is not written: a warning's
/// test refuses without the confirmation, which any local run provokes, so
/// none is listed as untested.
fn warned(root: &Path, operation: &Operation, warning: &Warning) -> Option<String> {
    let (file, name) = warning.test.split_once("::")?;
    let path = root.join(file);
    match written(&path, name) {
        Ok(true) => None,
        Ok(false) => Some(format!(
            "warning {}.{}: {} declares no test function `{name}`; write it",
            operation.id,
            warning.id,
            path.display()
        )),
        Err(error) => Some(format!(
            "warning {}.{}: its test file {} cannot be read: {error}",
            operation.id,
            warning.id,
            path.display()
        )),
    }
}
