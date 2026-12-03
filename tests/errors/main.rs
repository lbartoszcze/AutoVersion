//! The program's `errors check --root DIR` through the built binary: the error
//! catalogue src/errors declares, held to the wisent-errors standard with
//! each cause's test looked up under the root. On this checkout it answers
//! with the functionalities and causes it held and no problem; on a root
//! whose tests or list of untested causes break the standard it refuses,
//! status 1 and nothing printed, listing every problem whole; and the
//! invocations it does not take are refused with the usage, status 2.
//!
//! The binary reads nothing but the files under the root its argv names: no
//! HOME, no configuration, no environment. A broken root is a copy of this
//! checkout's own test files under the test's folder in
//! `CARGO_TARGET_TMPDIR`, inside the checkout's target/, with one file
//! changed.

#[path = "../support/program.rs"]
mod names;

use dane::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;

// A refusal ends as a failure, as Bash declares it:
// https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
const REFUSED: i32 = 1;
// The usage refusal ends as incorrect usage, as Bash declares it:
// https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
const USAGE_STATUS: i32 = 2;
const USAGE: &str = concat!(
    "usage:\n  ",
    crate::own_program!(),
    " [--json] decide --current VERSION --published-surface FILE --candidate-surface FILE [--breaking]\n  ",
    crate::own_program!(),
    " [--json] check --current VERSION --published-init FILE --candidate-init FILE [--expect VERSION] [--breaking] [--module-bindings]\n  ",
    crate::own_program!(),
    " surface --python-init FILE [--module-bindings]\n  ",
    crate::own_program!(),
    " [--json] order --older VERSION --newer VERSION\n  ",
    crate::own_program!(),
    " [--json] errors check --root DIR"
);

/// What the catalogue src/errors declares held on this checkout, as
/// `errors check --json` measured it: the counts every refusal of the
/// catalogue check names.
struct Held {
    functionalities: u64,
    causes: u64,
}

/// The test files the declared causes name, each copied into a broken root.
const TEST_FILES: &[&str] = &["tests/cli/main.rs", "tests/errors/main.rs", "tests/python/main.rs", "tests/rule/main.rs"];

const UNTESTED: &str = "tests/untested-causes.json";

const REMEDY: &str = "fix each problem the refusal lists: write the test function a cause names, or list it in tests/untested-causes.json with why no local state provokes it, and remove an entry the catalogue does not back";

fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A root holding a copy of this checkout's test files, under a folder of its own, emptied first.
fn copied_root(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("errors").join(name);
    match std::fs::remove_dir_all(&root) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{} could not be cleared: {error}", root.display()),
    }
    for file in TEST_FILES {
        let copy = root.join(file);
        std::fs::create_dir_all(copy.parent().expect("a test file lies in a folder")).expect("the test folder is made");
        std::fs::copy(checkout().join(file), &copy).expect("the test file is copied");
    }
    root
}

fn run(args: &[&str]) -> Output {
    std::process::Command::new(crate::own_bin!()).args(args).output().expect("the binary runs")
}

/// The status, the refusal sentence and the envelope of a refused run, which printed nothing.
fn refused(args: &[&str]) -> (Option<i32>, String, Value) {
    let output = run(args);
    assert!(output.stdout.is_empty(), "{args:?} printed {}", String::from_utf8_lossy(&output.stdout));
    let text = String::from_utf8(output.stderr).unwrap();
    let Some((sentence, line)) = text.trim_end().rsplit_once('\n') else {
        panic!("no envelope follows the refusal: {text}");
    };
    (output.status.code(), sentence.to_owned(), dane::from_str(line).unwrap())
}

/// `errors check` on `root`, refused for `problems`: the whole sentence, then
/// the envelope naming the catalogue check, its cause and its remedy.
fn assert_unmet(root: &Path, held: &Held, problems: &[String]) {
    let root = root.display().to_string();
    let (status, sentence, envelope) = refused(&["errors", "check", "--root", &root]);
    assert_eq!(
        (status, sentence),
        (
            Some(REFUSED),
            format!(
                "refused: the catalogue is below the error standard with the tests under {root}: {} problem(s) among the {} cause(s) of {} functionalities: {}",
                problems.len(),
                held.causes,
                held.functionalities,
                problems.join("; ")
            )
        )
    );
    assert_eq!(
        (envelope["failure_point"].as_str(), envelope["context"]["cause"].as_str(), envelope["remedy"].as_str()),
        (Some(concat!(crate::own_program!(), ".errors")), Some("standard-unmet"), Some(REMEDY)),
        "{envelope}"
    );
}

/// The usage refusal `args` gets, and the cause its envelope names.
fn usage(args: &[&str]) -> (Option<i32>, String, String) {
    let (status, sentence, envelope) = refused(args);
    assert_eq!(envelope["failure_point"], names::PROGRAM, "{envelope}");
    (status, sentence, envelope["context"]["cause"].as_str().unwrap().to_owned())
}

fn usage_of(reason: &str, cause: &str) -> (Option<i32>, String, String) {
    (Some(USAGE_STATUS), format!("{}: error: {reason}\n{USAGE}", names::PROGRAM), cause.to_owned())
}

#[test]
fn errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem() {
    let here = checkout().display().to_string();
    let output = run(&["--json", "errors", "check", "--root", &here]);
    assert!(output.status.success() && output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let answer = dane::from_slice::<Value>(&output.stdout).unwrap();
    assert_eq!(answer["problems"], json!([]), "every functionality and cause meets the standard, each cause's test written in this checkout");
    // The answer registers what the untested list leaves unverified: it lists
    // no cause, so nothing waits on a real component.
    let debt = json!({"list": UNTESTED, "listed": 0, "open": 0, "needs": []});
    assert_eq!(answer["untested_debt"], debt, "{answer}");
    let held = Held {
        functionalities: answer["functionalities"].as_u64().unwrap_or_else(|| panic!("{answer}: no count of functionalities")),
        causes: answer["causes"].as_u64().unwrap_or_else(|| panic!("{answer}: no count of causes")),
    };
    let lines = run(&["errors", "check", "--root", &here]);
    assert_eq!(
        String::from_utf8(lines.stdout).unwrap(),
        format!("functionalities: {}\ncauses: {}\nuntested_debt: {debt}\n", held.functionalities, held.causes)
    );

    // A root whose tests/rule/main.rs declares no test: every cause of the rule names one it lacks.
    let unwritten = copied_root("unwritten");
    std::fs::write(unwritten.join("tests/rule/main.rs"), "").unwrap();
    let rule_file = unwritten.join("tests/rule/main.rs").display().to_string();
    let missing = |cause: &str, test: &str| {
        format!(
            "cause {program}.rule.{cause}: {rule_file} declares no test function `{test}`, and {UNTESTED} does not list it; write the test, or list it with why no local state provokes it",
            program = names::PROGRAM
        )
    };
    assert_unmet(
        &unwritten,
        &held,
        &[
            missing("not-canonical", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("not-a-triple", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("not-numeric", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("empty-surface", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
            missing("slot-exhausted", "decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names"),
        ],
    );

    // A list of untested causes that is not a list.
    let unlisted = copied_root("not-a-list");
    let list = unlisted.join(UNTESTED);
    std::fs::write(&list, "{}").unwrap();
    let shape = format!("{} is not a list of {{operation, cause, test, why, needs}}", list.display());
    assert_unmet(&unlisted, &held, &[format!("{shape}: it holds {{}}")]);

    // A list naming a field an entry does not hold, a test already written, and a cause nobody declares.
    std::fs::write(
        &list,
        json!([
            {"cause": "nowhere", "where": "example"},
            {"operation": format!("{}.rule", names::PROGRAM), "cause": "slot-exhausted", "test": "tests/rule/main.rs::decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names", "why": "an example reason", "needs": null},
            {"operation": format!("{}.nothing", names::PROGRAM), "cause": "nowhere", "test": "tests/nowhere/main.rs::nothing", "why": "an example reason", "needs": null}
        ])
        .to_string(),
    )
    .unwrap();
    assert_unmet(
        &unlisted,
        &held,
        &[
            format!("{shape}: an entry is {}", json!({"cause": "nowhere", "where": "example"})),
            format!("cause {}.rule.slot-exhausted: its test tests/rule/main.rs::decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names is written, so {UNTESTED} must not list it; remove the entry", names::PROGRAM),
            format!("{UNTESTED} lists {}.nothing.nowhere, which the catalogue does not declare; remove the entry", names::PROGRAM),
        ],
    );

    // A list and a test file that exist and cannot be read (a folder stands
    // where each file is): each is named with the reading error.
    let unreadable = copied_root("unreadable");
    let list = unreadable.join(UNTESTED);
    std::fs::remove_file(&list).unwrap();
    std::fs::create_dir_all(&list).unwrap();
    let root = unreadable.display().to_string();
    let (status, sentence, envelope) = refused(&["errors", "check", "--root", &root]);
    assert_eq!(status, Some(REFUSED), "{sentence}");
    assert!(sentence.contains(&list.display().to_string()), "the unreadable list is named: {sentence}");
    assert_eq!(envelope["context"]["cause"].as_str(), Some("standard-unmet"), "{envelope}");

    assert_eq!(usage(&["errors"]), usage_of("the following argument is required: errors check", "command-refused"));
    assert_eq!(usage(&["errors", "list"]), usage_of("invalid choice: errors list", "command-refused"));
    assert_eq!(usage(&["errors", "check"]), usage_of("the following argument is required: --root", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root"]), usage_of("--root needs a value", "flag-incomplete"));
    assert_eq!(usage(&["errors", "check", "--root", &here, "--breaking"]), usage_of("unrecognized argument: --breaking", "flag-unrecognized"));
}
