//! The rule's edges through the built program's `decide`, one story: every
//! refusal kind in turn, each with the cause its envelope names: every slot that cannot
//! advance (major, minor and patch, stable and under major 0), a slot that is
//! empty or too large for a number, and an empty candidate surface beside the
//! answer asked with `--json` after the command. Refusals are whole, with
//! status 1: the rule declined to invent an answer. `decide`'s answers, its
//! flag refusals and the documents it cannot read are tests/cli/main.rs.
//!
//! The binary reads nothing but the surface files its argv names: no HOME, no
//! configuration, no environment. Each test writes them under its own folder
//! in `CARGO_TARGET_TMPDIR`, the build's own temporary folder.

#[macro_use]
#[path = "../support/names.rs"]
mod names;

use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Output;

const REFUSED: i32 = 1;

struct Case {
    root: PathBuf,
}

impl Case {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("rule-{name}"));
        // failure: nothing to clear on a first run; a folder an earlier run left that cannot be removed holds only this case's files, each written over.
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn surface(&self, name: &str, names: &[&str]) -> String {
        let path = self.root.join(name);
        std::fs::write(&path, json!({"surface": names}).to_string()).unwrap();
        path.display().to_string()
    }
}

fn program(args: &[&str]) -> Output {
    std::process::Command::new(own_bin!()).args(args).output().expect("the binary runs")
}

/// The status and the refusal of a refused run, which printed nothing.
fn refused(args: &[&str]) -> (Option<i32>, String) {
    let output = program(args);
    assert!(output.stdout.is_empty(), "{args:?} printed {}", String::from_utf8_lossy(&output.stdout));
    (output.status.code(), refusal(&output.stderr).0)
}

/// What a refusal printed on stderr: the sentence it has always printed, and
/// the envelope on the line after it, which names one of the program's
/// functionalities, its code, the remedy and the declared cause.
fn refusal(stderr: &[u8]) -> (String, Value) {
    let text = String::from_utf8(stderr.to_vec()).unwrap();
    let Some((sentence, line)) = text.trim_end().rsplit_once('\n') else {
        panic!("no envelope follows the refusal: {text}");
    };
    let envelope: Value = serde_json::from_str(line).unwrap();
    assert!(envelope["failure_point"].as_str().is_some_and(|point| point.starts_with(own_id!())), "{envelope}");
    assert!(envelope["error_code"].is_string() && envelope["remedy"].is_string() && envelope["context"]["cause"].is_string(), "{envelope}");
    (sentence.to_owned(), envelope)
}

/// The rule's cause the envelope names when `decide` refuses `current` with
/// the two surfaces.
fn rule_cause(current: &str, published: &str, candidate: &str) -> String {
    let envelope = refusal(&program(&["decide", "--current", current, "--published-surface", published, "--candidate-surface", candidate]).stderr).1;
    assert_eq!(envelope["failure_point"], concat!(own_id!(), ".rule"), "{envelope}");
    envelope["context"]["cause"].as_str().unwrap().to_owned()
}

#[test]
fn decide_refuses_each_version_and_surface_the_rule_cannot_advance_and_answers_a_set_of_names() {
    let case = Case::new("rule");
    let ab = case.surface("ab.json", &["a", "b"]);
    let abc = case.surface("abc.json", &["a", "b", "c"]);
    let a = case.surface("a.json", &["a"]);

    let largest = u128::MAX;
    let exhausted = |version: String, slot: &str| {
        (Some(REFUSED), format!("refused: {version} cannot advance its {slot} slot: {largest} is the largest number a slot holds; name the next version explicitly"))
    };
    let decide = |current: &str, candidate: &str| refused(&["decide", "--current", current, "--published-surface", &ab, "--candidate-surface", candidate]);
    let major = format!("{largest}.0.0");
    assert_eq!(decide(&major, &a), exhausted(major.clone(), "major"), "a breaking change advances the major slot");
    let patch = format!("1.2.{largest}");
    assert_eq!(decide(&patch, &ab), exhausted(patch.clone(), "patch"), "an internal change advances the patch slot");
    let unstable_minor = format!("0.{largest}.1");
    assert_eq!(decide(&unstable_minor, &a), exhausted(format!("0.{largest}.1"), "minor"), "a breaking change under major 0 advances the minor slot");
    let unstable_patch = format!("0.4.{largest}");
    assert_eq!(decide(&unstable_patch, &abc), exhausted(unstable_patch.clone(), "patch"), "an additive change under major 0 advances the patch slot");
    assert_eq!(rule_cause(&major, &ab, &a), "slot-exhausted");

    let numeric = |current: &str, cause: String| {
        (Some(REFUSED), format!("refused: {current:?} is not numeric in every slot ({cause}), so advancing it would invent an ordering; name the next version explicitly"))
    };
    assert_eq!(decide("1..3", &ab), numeric("1..3", "slot \"\" is not all digits".to_owned()));
    let too_large = "340282366920938463463374607431768211456";
    let error = too_large.parse::<u128>().unwrap_err();
    let current = format!("1.{too_large}.0");
    assert_eq!(decide(&current, &ab), numeric(&current, format!("slot {too_large:?} holds no unsigned 128-bit number: {error}")));
    assert_eq!(
        decide("1.2.3.4", &ab),
        (Some(REFUSED), "refused: \"1.2.3.4\" is not a major.minor.patch triple, so there is no slot to advance; name the next version explicitly".to_owned())
    );
    assert_eq!(
        decide("1.2.3+build", &ab),
        (Some(REFUSED), "refused: \"1.2.3+build\" is not a canonical coordinate: expected a non-empty segment of alphanumerics, '.', '_' and '-', with no surrounding whitespace".to_owned())
    );
    for (current, cause) in [("1..3", "not-numeric"), ("1.2.3.4", "not-a-triple"), ("1.2.3+build", "not-canonical")] {
        assert_eq!(rule_cause(current, &ab, &ab), cause, "{current}");
    }

    let empty = case.surface("empty.json", &[]);
    let emptied = |path: &str, side: &str| {
        (
            Some(REFUSED),
            format!("refused: {path}: the {side} surface is empty, which is far more likely to be a broken extractor than a product that promises nothing; correct the surface extraction so it lists the product's public names"),
        )
    };
    assert_eq!(decide("1.2.3", &empty), emptied(&empty, "candidate"));
    let also_empty = case.surface("also-empty.json", &[]);
    assert_eq!(
        refused(&["decide", "--current", "1.2.3", "--published-surface", &also_empty, "--candidate-surface", &empty]),
        emptied(&also_empty, "published"),
        "the published surface is read first, so it is the one named when both are empty"
    );
    assert_eq!(rule_cause("1.2.3", &ab, &empty), "empty-surface");

    let duplicated = case.surface("duplicated.json", &["b", "a", "b"]);
    let output = program(&["decide", "--current", "1.2.3", "--published-surface", &ab, "--candidate-surface", &duplicated, "--json"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({"current": "1.2.3", "change": "internal", "next": "1.2.4", "removed": [], "added": []}),
        "a surface is a set of names: order and repetition change nothing"
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("{\n  \"added\": [],\n  \"change\": \"internal\","), "keys sorted and indented: {text}");
}
