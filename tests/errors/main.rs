//! `autoversion errors check --root DIR` through the built binary: the error
//! catalogue src/errors declares, held to the wisent-errors standard with
//! each cause's test looked up under DIR. On this checkout it answers with
//! the functionalities and causes it held and no problem; on a folder whose
//! tests or list of untested causes break the standard it refuses, status 1
//! and nothing printed, listing every problem whole; and the invocations it
//! does not take are refused with the usage, status 2.
//!
//! The binary reads nothing but the files under the folder its argv names:
//! no HOME, no configuration, no environment. A broken folder is a copy of
//! this checkout's own test files under the test's folder in
//! `CARGO_TARGET_TMPDIR`, the build's temporary folder kompilator names, with
//! one file changed.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;

const REFUSED: i32 = 1;
const USAGE_STATUS: i32 = 2;
const USAGE: &str = "usage:
  autoversion [--json] decide --current VERSION --published-surface FILE --candidate-surface FILE [--breaking]
  autoversion [--json] check --current VERSION --published-init FILE --candidate-init FILE [--expect VERSION] [--breaking] [--module-bindings]
  autoversion surface --python-init FILE [--module-bindings]
  autoversion [--json] order --older VERSION --newer VERSION
  autoversion [--json] errors check --root DIR";

/// The functionalities and causes src/errors declares.
const FUNCTIONALITIES: usize = 8;
const CAUSES: usize = 22;

/// The test files the declared causes name, each copied into a broken folder.
const TEST_FILES: &[&str] = &["tests/cli/main.rs", "tests/errors/main.rs", "tests/python/main.rs", "tests/rule/main.rs"];

const UNTESTED: &str = "tests/untested-causes.json";

const REMEDY: &str = "fix each problem the refusal lists: write the test function a cause names, or list it in tests/untested-causes.json with why no local state provokes it, and remove an entry the catalogue does not back";

fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A folder holding a copy of this checkout's test files, under a folder of its own, emptied first.
fn copied_folder(name: &str) -> PathBuf {
    let copied = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("errors").join(name);
    match std::fs::remove_dir_all(&copied) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{} could not be cleared: {error}", copied.display()),
    }
    for file in TEST_FILES {
        let copy = copied.join(file);
        std::fs::create_dir_all(copy.parent().expect("a test file lies in a folder")).expect("the test folder is made");
        std::fs::copy(checkout().join(file), &copy).expect("the test file is copied");
    }
    copied
}

fn autoversion(args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_autoversion")).args(args).output().expect("the binary runs")
}

/// The status, the refusal sentence and the envelope of a refused run, which printed nothing.
fn refused(args: &[&str]) -> (Option<i32>, String, Value) {
    let output = autoversion(args);
    assert!(output.stdout.is_empty(), "{args:?} printed {}", String::from_utf8_lossy(&output.stdout));
    let text = String::from_utf8(output.stderr).unwrap();
    let Some((sentence, line)) = text.trim_end().rsplit_once('\n') else {
        panic!("no envelope follows the refusal: {text}");
    };
    (output.status.code(), sentence.to_owned(), serde_json::from_str(line).unwrap())
}

/// `errors check` on `folder`, refused for `problems`: the whole sentence, then
/// the envelope naming the catalogue check, its cause and its remedy.
fn assert_unmet(folder: &Path, problems: &[String]) {
    let folder = folder.display().to_string();
    let (status, sentence, envelope) = refused(&["errors", "check", "--root", &folder]);
    assert_eq!(
        (status, sentence),
        (
            Some(REFUSED),
            format!(
                "refused: the catalogue is below the error standard with the tests under {folder}: {} problem(s) among the {CAUSES} cause(s) of {FUNCTIONALITIES} functionalities: {}",
                problems.len(),
                problems.join("; ")
            )
        )
    );
    assert_eq!(
        (envelope["failure_point"].as_str(), envelope["context"]["cause"].as_str(), envelope["remedy"].as_str()),
        (Some("autoversion.errors"), Some("standard-unmet"), Some(REMEDY)),
        "{envelope}"
    );
}

/// The usage refusal `args` gets, and the cause its envelope names.
fn usage(args: &[&str]) -> (Option<i32>, String, String) {
    let (status, sentence, envelope) = refused(args);
    assert_eq!(envelope["failure_point"], "autoversion", "{envelope}");
    (status, sentence, envelope["context"]["cause"].as_str().unwrap().to_owned())
}

fn usage_of(reason: &str, cause: &str) -> (Option<i32>, String, String) {
    (Some(USAGE_STATUS), format!("autoversion: error: {reason}\n{USAGE}"), cause.to_owned())
}

#[test]
fn errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem() {
    let here = checkout().display().to_string();
    let output = autoversion(&["--json", "errors", "check", "--root", &here]);
    assert!(output.status.success() && output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({"functionalities": FUNCTIONALITIES, "causes": CAUSES, "problems": []}),
        "every functionality and cause meets the standard, each cause's test written in this checkout"
    );
    let lines = autoversion(&["errors", "check", "--root", &here]);
    assert_eq!(String::from_utf8(lines.stdout).unwrap(), format!("functionalities: {FUNCTIONALITIES}\ncauses: {CAUSES}\n"));

    // A folder whose tests/rule/main.rs declares no test: every cause of the rule names one it lacks.
    let unwritten = copied_folder("unwritten");
    std::fs::write(unwritten.join("tests/rule/main.rs"), "").unwrap();
    let rule_file = unwritten.join("tests/rule/main.rs").display().to_string();
    let missing = |cause: &str, test: &str| {
        format!(
            "cause autoversion.rule.{cause}: {rule_file} declares no test function `{test}`, and {UNTESTED} does not list it; write the test, or list it with why no local state provokes it"
        )
    };
    assert_unmet(
        &unwritten,
        &[
            missing("not-canonical", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("not-a-triple", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("not-numeric", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("empty-surface", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("slot-exhausted", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
        ],
    );

    // A list of untested causes that is not a list.
    let unlisted = copied_folder("not-a-list");
    let list = unlisted.join(UNTESTED);
    std::fs::write(&list, "{}").unwrap();
    let shape = format!("{} is not a list of {{operation, cause, test, why}}", list.display());
    assert_unmet(&unlisted, &[format!("{shape}: it holds {{}}")]);

    // A list naming a field an entry does not hold, a test already written, and a cause nobody declares.
    std::fs::write(
        &list,
        json!([
            {"cause": "nowhere", "where": "example"},
            {"operation": "autoversion.rule", "cause": "slot-exhausted", "test": "tests/rule/main.rs::decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names", "why": "an example reason"},
            {"operation": "autoversion.nothing", "cause": "nowhere", "test": "tests/nowhere/main.rs::nothing", "why": "an example reason"}
        ])
        .to_string(),
    )
    .unwrap();
    assert_unmet(
        &unlisted,
        &[
            format!("{shape}: an entry is {}", json!({"cause": "nowhere", "where": "example"})),
            format!("cause autoversion.rule.slot-exhausted: its test tests/rule/main.rs::decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names is written, so {UNTESTED} must not list it; remove the entry"),
            format!("{UNTESTED} lists autoversion.nothing.nowhere, which the catalogue does not declare; remove the entry"),
        ],
    );

    assert_eq!(usage(&["errors"]), usage_of("the following argument is required: errors check", "command-refused"));
    assert_eq!(usage(&["errors", "list"]), usage_of("invalid choice: errors list", "command-refused"));
    assert_eq!(usage(&["errors", "check"]), usage_of("the following argument is required: --root", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root"]), usage_of("--root needs a value", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root", &here, "--breaking"]), usage_of("unrecognized argument: --breaking", "flag-unrecognized"));
}
