//! `autoversion errors check --root DIR` through the built binary: the error
//! catalogue src/errors declares, held to the wisent-errors standard with
//! each cause's test looked up under DIR. On this checkout it answers with
//! the functionalities and causes it held and no problem; a DIR that is no
//! folder it can list is refused naming the path and the system's answer; on
//! a folder whose tests or list of untested causes break the standard (a test
//! unwritten or unreadable, an entry naming another test, without why, for a
//! written test or an undeclared cause, a list unreadable, not JSON or not a
//! list) it refuses, status 1 and nothing printed, listing every problem
//! whole; and the invocations it does not take are refused with the usage,
//! status 2.
//!
//! The binary reads nothing but the files under the folder its argv names:
//! no HOME, no configuration, no environment. A broken folder is a copy of
//! this checkout's own test files under the test's folder in
//! `CARGO_TARGET_TMPDIR`, the build's temporary folder kompilator names, with
//! one file changed.

#[macro_use]
#[path = "../support/names.rs"]
mod names;

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;

const REFUSED: i32 = 1;
const USAGE_STATUS: i32 = 2;
const USAGE: &str = concat!(
    "usage:\n",
    "  ", own_program!(), " [--json] decide --current VERSION --published-surface FILE --candidate-surface FILE [--breaking]\n",
    "  ", own_program!(), " [--json] check --current VERSION --published-init FILE --candidate-init FILE [--expect VERSION] [--breaking] [--module-bindings]\n",
    "  ", own_program!(), " surface --python-init FILE [--module-bindings]\n",
    "  ", own_program!(), " [--json] order --older VERSION --newer VERSION\n",
    "  ", own_program!(), " [--json] errors check --root DIR"
);

/// The functionalities and causes src/errors declares.
const FUNCTIONALITIES: usize = 8;
const CAUSES: usize = 23;

/// The functionality `errors check` refuses as, and the layer of the rule
/// whose causes the broken folders break.
const ERRORS: &str = concat!(own_id!(), ".errors");
const RULE: &str = concat!(own_id!(), ".rule");

/// The test files the declared causes name, each copied into a broken folder.
const TEST_FILES: &[&str] = &["tests/cli/main.rs", "tests/errors/main.rs", "tests/python/main.rs", "tests/rule/main.rs"];

const UNTESTED: &str = "tests/untested-causes.json";

/// The test every cause of the rule names.
const RULE_TEST: &str = "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names";

const UNMET_REMEDY: &str = "fix each problem the refusal lists: write the test function a cause names, or list it in tests/untested-causes.json with why no local state provokes it, and remove an entry the catalogue does not back";
const UNREADABLE_REMEDY: &str =
    concat!("name the repository's checkout with --root, a folder that exists and this user can read, by a path from the directory ", own_program!(), " runs in");

fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The folder of case `name`, emptied first.
fn case_folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("errors").join(name);
    match std::fs::remove_dir_all(&folder) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{} could not be cleared: {error}", folder.display()),
    }
    folder
}

/// A folder holding a copy of this checkout's test files, under a folder of its own, emptied first.
fn copied_folder(name: &str) -> PathBuf {
    let copied = case_folder(name);
    for file in TEST_FILES {
        let copy = copied.join(file);
        std::fs::create_dir_all(copy.parent().expect("a test file lies in a folder")).expect("the test folder is made");
        std::fs::copy(checkout().join(file), &copy).expect("the test file is copied");
    }
    copied
}

fn program(args: &[&str]) -> Output {
    std::process::Command::new(own_bin!()).args(args).output().expect("the binary runs")
}

/// The status, the refusal sentence and the envelope of a refused run, which printed nothing.
fn refused(args: &[&str]) -> (Option<i32>, String, Value) {
    let output = program(args);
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
        (Some(ERRORS), Some("standard-unmet"), Some(UNMET_REMEDY)),
        "{envelope}"
    );
}

/// `errors check` on `path`, which is no folder it can list: the path and
/// the system's answer, then the envelope naming the cause and its remedy.
fn assert_unreadable(path: &Path) {
    let error = std::fs::read_dir(path).expect_err("the path is no folder that can be listed");
    let shown = path.display().to_string();
    let (status, sentence, envelope) = refused(&["errors", "check", "--root", &shown]);
    assert_eq!((status, sentence), (Some(REFUSED), format!("refused: {shown}: {error}")));
    assert_eq!(
        (envelope["failure_point"].as_str(), envelope["context"]["cause"].as_str(), envelope["remedy"].as_str()),
        (Some(ERRORS), Some("checkout-unreadable"), Some(UNREADABLE_REMEDY)),
        "{envelope}"
    );
}

/// The usage refusal `args` gets, and the cause its envelope names.
fn usage(args: &[&str]) -> (Option<i32>, String, String) {
    let (status, sentence, envelope) = refused(args);
    assert_eq!(envelope["failure_point"], own_id!(), "{envelope}");
    (status, sentence, envelope["context"]["cause"].as_str().unwrap().to_owned())
}

fn usage_of(reason: &str, cause: &str) -> (Option<i32>, String, String) {
    (Some(USAGE_STATUS), format!(concat!(own_program!(), ": error: {}\n{}"), reason, USAGE), cause.to_owned())
}

#[test]
fn errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem() {
    let here = checkout().display().to_string();
    let output = program(&["--json", "errors", "check", "--root", &here]);
    assert!(output.status.success() && output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({"functionalities": FUNCTIONALITIES, "causes": CAUSES, "problems": []}),
        "every functionality and cause meets the standard, each cause's test written in this checkout"
    );
    let lines = program(&["errors", "check", "--root", &here]);
    assert_eq!(String::from_utf8(lines.stdout).unwrap(), format!("functionalities: {FUNCTIONALITIES}\ncauses: {CAUSES}\n"));

    // A --root that names no folder, and one that names a file.
    let absent = case_folder("absent");
    assert_unreadable(&absent);
    let file = case_folder("file");
    std::fs::create_dir_all(&file).unwrap();
    let file = file.join("checkout.txt");
    std::fs::write(&file, "a file, not a checkout").unwrap();
    assert_unreadable(&file);

    // A folder whose tests/rule/main.rs declares no test: each cause of the
    // rule that tests/untested-causes.json does not excuse names the test it
    // lacks, an entry naming another test than its cause is refused, and so
    // is one that says no why; the entry with its cause's test and a why
    // excuses its cause.
    let unwritten = copied_folder("unwritten");
    std::fs::write(unwritten.join("tests/rule/main.rs"), "").unwrap();
    let rule_file = unwritten.join("tests/rule/main.rs").display().to_string();
    let rule_test = format!("tests/rule/main.rs::{RULE_TEST}");
    let untested = |cause: &str, test: &str, why: &str| json!({"operation": RULE, "cause": cause, "test": test, "why": why});
    std::fs::write(
        unwritten.join(UNTESTED),
        json!([
            untested("not-canonical", &rule_test, "an example reason"),
            untested("not-a-triple", "tests/rule/main.rs::another_test", "an example reason"),
            untested("not-numeric", &rule_test, " "),
        ])
        .to_string(),
    )
    .unwrap();
    let missing = |cause: &str| {
        format!(
            "cause {RULE}.{cause}: {rule_file} declares no test function `{RULE_TEST}`, and {UNTESTED} does not list it; write the test, or list it with why no local state provokes it"
        )
    };
    assert_unmet(
        &unwritten,
        &[
            format!("cause {RULE}.not-a-triple: {UNTESTED} lists test tests/rule/main.rs::another_test, but the cause names {rule_test}"),
            format!("cause {RULE}.not-numeric: {UNTESTED} lists it without why no local state provokes it"),
            missing("empty-surface"),
            missing("slot-exhausted"),
        ],
    );

    // A folder whose tests/rule/main.rs cannot be read: each cause of the rule names it.
    let unreadable_tests = copied_folder("unreadable-tests");
    let rule_path = unreadable_tests.join("tests/rule/main.rs");
    std::fs::remove_file(&rule_path).unwrap();
    std::fs::create_dir(&rule_path).unwrap();
    let error = std::fs::read_to_string(&rule_path).expect_err("a folder is no test file");
    let unread = |cause: &str| format!("cause {RULE}.{cause}: its test file {} cannot be read: {error}", rule_path.display());
    assert_unmet(
        &unreadable_tests,
        &[unread("not-canonical"), unread("not-a-triple"), unread("not-numeric"), unread("empty-surface"), unread("slot-exhausted")],
    );

    // A list of untested causes that cannot be read, is not JSON, or is not a list.
    let unlisted = copied_folder("not-a-list");
    let list = unlisted.join(UNTESTED);
    std::fs::create_dir(&list).unwrap();
    let error = std::fs::read_to_string(&list).expect_err("a folder is no list");
    assert_unmet(&unlisted, &[format!("{} cannot be read: {error}", list.display())]);
    std::fs::remove_dir(&list).unwrap();
    let shape = format!("{} is not a list of {{operation, cause, test, why}}", list.display());
    std::fs::write(&list, "[").unwrap();
    let error = serde_json::from_str::<Value>("[").expect_err("an unclosed list is no JSON");
    assert_unmet(&unlisted, &[format!("{shape}: {error}")]);
    std::fs::write(&list, "{}").unwrap();
    assert_unmet(&unlisted, &[format!("{shape}: it holds {{}}")]);

    // A list naming a field an entry does not hold, a test already written, and a cause nobody declares.
    let nothing = concat!(own_id!(), ".nothing");
    std::fs::write(
        &list,
        json!([
            {"cause": "nowhere", "where": "example"},
            untested("slot-exhausted", &rule_test, "an example reason"),
            {"operation": nothing, "cause": "nowhere", "test": "tests/nowhere/main.rs::nothing", "why": "an example reason"}
        ])
        .to_string(),
    )
    .unwrap();
    assert_unmet(
        &unlisted,
        &[
            format!("{shape}: an entry is {}", json!({"cause": "nowhere", "where": "example"})),
            format!("cause {RULE}.slot-exhausted: its test {rule_test} is written, so {UNTESTED} must not list it; remove the entry"),
            format!("{UNTESTED} lists {nothing}.nowhere, which the catalogue does not declare; remove the entry"),
        ],
    );

    assert_eq!(usage(&["errors"]), usage_of("the following argument is required: errors check", "command-refused"));
    assert_eq!(usage(&["errors", "list"]), usage_of("invalid choice: errors list", "command-refused"));
    assert_eq!(usage(&["errors", "check"]), usage_of("the following argument is required: --root", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root"]), usage_of("--root needs a value", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root", &here, "--breaking"]), usage_of("unrecognized argument: --breaking", "flag-unrecognized"));
}
