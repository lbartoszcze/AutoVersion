//! docs/FIXTURES.md, the contract between ports, held against the built
//! `autoversion` as a person runs it. The cases are read the way the fixtures
//! document says a port reads them (the first fenced block, parsed as JSON),
//! and each is asked of the binary through the one command that answers it:
//! `decide` for the classification and refusal cases, `order` for the
//! ordering cases. One test per command, its story whole.
//!
//! `decide` reads nothing but the two surface documents its argv names, which
//! each case writes under its own folder in `CARGO_TARGET_TMPDIR` (inside the
//! checkout's target/); neither command reads HOME, a configuration or the
//! environment, so the cases cannot touch an operator's state.
//!
//! A classification must print, as JSON, the whole decision the fixture names.
//! A refusal must exit 1 with nothing on stdout, and print on stderr the whole
//! sentence that case is refused with, then the wisent-errors envelope naming
//! `autoversion.rule`, the fixture's refusal kind as its cause, the cause's
//! failure and reason around that sentence, and its remedy. The sentences are
//! the ones src/lib.rs builds and src/errors/layers/rule.rs declares, the same ones
//! tests/rule/main.rs holds. An ordering must answer newer one way and not the
//! other. Every disagreement is listed before the test fails, so a port's
//! author reads them all at once.
//!
//! The refusals `decide` and `order` share with every command (a missing or
//! unknown flag, an unreadable or malformed surface document) are not cases of
//! the fixtures; tests/cli/main.rs and tests/rule/main.rs hold them.

use std::path::PathBuf;
use std::process::Output;

use dane::{json, Value};

/// The status a refusal of the rule ends with: the rule declined to invent an
/// answer, a failure as Bash declares it:
/// https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
const REFUSED: i32 = 1;

/// `u128::MAX + 1` in decimal, the slot no unsigned 128-bit number holds:
/// the largest slot's digits counted up by one, carrying through each nine.
fn past_largest() -> String {
    let mut digits = u128::MAX.to_string().into_bytes();
    for digit in digits.iter_mut().rev() {
        if *digit != b'9' {
            *digit += 1;
            return String::from_utf8(digits).expect("decimal digits are ASCII");
        }
        *digit = b'0';
    }
    String::from_utf8(std::iter::once(b'1').chain(digits).collect()).expect("decimal digits are ASCII")
}

fn fixtures() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/FIXTURES.md");
    // failure: a fixtures file that cannot be read fails the case, naming the path and the system's reason.
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()));
    // The first fenced block opens with its info string (`json`) on its own line.
    // failure: a document with no fenced block fails the case, naming the path.
    // fallback: a fence that is never closed holds the rest of the document.
    let fenced = text
        .split_once("```")
        .map(|(_, rest)| rest.split_once("```").map_or(rest, |(block, _)| block))
        .unwrap_or_else(|| panic!("{} holds no fenced block", path.display()));
    // fallback: a block with no info-string line is all body, so the whole block is read as JSON.
    let body = fenced.split_once('\n').map_or(fenced, |(_, rest)| rest);
    // failure: a first block that is not JSON fails the case, naming the path and the parser's reason.
    dane::from_str(body).unwrap_or_else(|error| panic!("the first fenced block of {} is not JSON: {error}", path.display()))
}

/// The section `name` of the fixtures, every case of it.
fn section<'a>(cases: &'a Value, name: &str) -> &'a [Value] {
    // failure: a fixtures document without the section fails the case, naming the section.
    cases[name].as_array().unwrap_or_else(|| panic!("docs/FIXTURES.md holds no {name:?} section")).as_slice()
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    // failure: a case without the field fails, naming the field and printing the case.
    case[key].as_str().unwrap_or_else(|| panic!("a case of docs/FIXTURES.md has no textual {key:?}: {case}"))
}

/// A folder of the command's own, emptied: the tests run in parallel.
fn folder(command: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("conformance").join(command);
    match std::fs::remove_dir_all(&root) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("{} could not be cleared: {error}", root.display()),
    }
    std::fs::create_dir_all(&root).expect("the command's folder is made");
    root
}

fn autoversion(args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_autoversion")).args(args).output().expect("the binary runs")
}

/// The surface `names` as a surface document under `root`, named after `case` and `side`.
fn surface(root: &PathBuf, case: &str, side: &str, names: &Value) -> String {
    let path = root.join(format!("{case}-{side}.json"));
    std::fs::write(&path, json!({ "surface": names }).to_string()).expect("the surface is written");
    path.display().to_string()
}

/// `autoversion --json decide` for the fixture case written as surfaces `case`.
fn decide(root: &PathBuf, case: &str, fixture: &Value) -> Output {
    let published = surface(root, case, "published", &fixture["published"]);
    let candidate = surface(root, case, "candidate", &fixture["candidate"]);
    let mut args = vec!["--json", "decide", "--current", text(fixture, "current"), "--published-surface", published.as_str(), "--candidate-surface", candidate.as_str()];
    if fixture["declared_breaking"] == json!(true) {
        args.push("--breaking");
    }
    autoversion(&args)
}

/// The names of a fixture's list in the order the binary prints them: sorted, each once.
fn sorted(names: &Value) -> Value {
    let names: std::collections::BTreeSet<&str> =
        names.as_array().expect("a list of names").iter().map(|name| name.as_str().expect("a name")).collect();
    json!(names)
}

/// The whole sentence `decide` refuses each refusal case of the fixtures
/// with, by the case's name.
fn refusal_sentence(name: &str) -> String {
    let largest = u128::MAX;
    let wider = past_largest();
    match name {
        "three slots with no numeric one would mean inventing an ordering" => {
            "\"x.y.z\" is not numeric in every slot (slot \"x\" is not all digits), so advancing it would invent an ordering; name the next version explicitly".to_owned()
        }
        "a mutable alias is a legal segment and still not a version" => {
            "\"latest\" is not a major.minor.patch triple, so there is no slot to advance; name the next version explicitly".to_owned()
        }
        "surrounding whitespace does not survive a path or a key" => {
            "\"latest \" is not a canonical coordinate: expected a non-empty segment of alphanumerics, '.', '_' and '-', with no surrounding whitespace".to_owned()
        }
        "a character outside the canonical set is refused" => {
            "\"latest+local\" is not a canonical coordinate: expected a non-empty segment of alphanumerics, '.', '_' and '-', with no surrounding whitespace".to_owned()
        }
        "an empty published surface means a broken extractor, not a total removal" => {
            "the published surface is empty, which is far more likely to be a broken extractor than a product that promises nothing".to_owned()
        }
        "an empty candidate surface means the same" => {
            "the candidate surface is empty, which is far more likely to be a broken extractor than a product that promises nothing".to_owned()
        }
        "a slot at the largest number it holds cannot advance, and is never wrapped to zero" => {
            format!("1.0.{largest} cannot advance its patch slot: {largest} is the largest number a slot holds; name the next version explicitly")
        }
        "a slot wider than an unsigned 128-bit number is refused at parse, whatever the implementation's integers hold" => {
            let error = wider.parse::<u128>().expect_err("the slot is wider than u128");
            format!("\"1.0.{wider}\" is not numeric in every slot (slot \"{wider}\" holds no unsigned 128-bit number: {error}), so advancing it would invent an ordering; name the next version explicitly")
        }
        other => panic!("docs/FIXTURES.md has a refusal case {other:?} whose sentence this test does not hold; run it and add the sentence"),
    }
}

/// What src/errors/layers/rule.rs declares for each refusal kind of the fixtures:
/// what failed, why, and what fixes it.
fn declared(kind: &str) -> (&'static str, &'static str, &'static str) {
    match kind {
        "not-canonical" => (
            "reading the current version",
            "the version is not a canonical coordinate: empty, or holding whitespace or a character other than alphanumerics, '.', '_' and '-'",
            "pass --current as the version exactly as published, such as 1.2.3, with no surrounding whitespace or build metadata",
        ),
        "not-a-triple" => (
            "reading the current version as major.minor.patch",
            "the version does not have exactly three slots, so there is no slot to advance",
            "name the next version explicitly, or pass --current as a major.minor.patch version",
        ),
        "not-numeric" => (
            "reading each slot of the current version as a number",
            "a slot is not all digits or holds no unsigned 128-bit number, and advancing it would invent an ordering",
            "name the next version explicitly, or pass --current as a version whose three slots are numbers",
        ),
        "empty-surface" => (
            "reading the published and candidate surfaces",
            "a surface holds no name, which is far more likely a broken extractor than a product that promises nothing",
            "correct the surface extraction so it lists the product's public names, then ask again",
        ),
        "slot-exhausted" => (
            "advancing the current version",
            "the slot the change advances already holds the largest number a slot holds, and wrapping it would make a smaller next version",
            "name the next version explicitly",
        ),
        other => panic!("docs/FIXTURES.md names a refusal kind {other:?} src/errors/layers/rule.rs declares no cause for"),
    }
}

/// Where the binary's refusal of one case departs from the fixture, if it does.
fn refusal_disagreement(output: &Output, name: &str, kind: &str) -> Option<String> {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let seen = format!("status {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code());
    if output.status.code() != Some(REFUSED) || !stdout.is_empty() {
        return Some(format!("{name}: {seen}; the fixture says it is refused as {kind}"));
    }
    let sentence = refusal_sentence(name);
    let Some((printed, line)) = stderr.trim_end().rsplit_once('\n') else {
        return Some(format!("{name}: no envelope follows the refusal: {seen}"));
    };
    if printed != format!("refused: {sentence}") {
        return Some(format!("{name}: refused with {printed:?}, the sentence is {sentence:?}"));
    }
    let envelope: Value = match dane::from_str(line) {
        Ok(envelope) => envelope,
        Err(error) => return Some(format!("{name}: the envelope {line:?} is not JSON: {error}")),
    };
    let (failed, cause, remedy) = declared(kind);
    let wanted = (json!("autoversion.rule"), json!(kind), json!(format!("{failed}: {cause}; observed: {sentence}")), json!(remedy));
    let got = (envelope["failure_point"].clone(), envelope["context"]["cause"].clone(), envelope["detail"].clone(), envelope["remedy"].clone());
    (got != wanted).then(|| format!("{name}: the envelope says {got:?}, the fixture's kind {kind} declares {wanted:?}"))
}

fn decide_answers_every_classification_and_refuses_every_refusal_case_of_the_fixtures() {
    let cases = fixtures();
    let root = folder("decide");
    let mut disagreements = Vec::new();
    for (index, case) in section(&cases, "classify").iter().enumerate() {
        let name = text(case, "name");
        let output = decide(&root, &format!("classify-{index}"), case);
        let expect = &case["expect"];
        let wanted = json!({
            "current": text(case, "current"),
            "change": expect["class"],
            "next": expect["next"],
            "removed": sorted(&expect["removed"]),
            "added": sorted(&expect["added"]),
        });
        let answered = dane::from_slice::<Value>(&output.stdout);
        match answered {
            Ok(decided) if output.status.success() && output.stderr.is_empty() && decided == wanted => {}
            _ => disagreements.push(format!(
                "{name}: status {:?}, stdout {:?}, stderr {:?}; the fixture says {wanted}",
                output.status.code(),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )),
        }
    }
    for (index, case) in section(&cases, "refuse").iter().enumerate() {
        let name = text(case, "name");
        let kind = text(&case["expect"], "refusal");
        let output = decide(&root, &format!("refuse-{index}"), case);
        disagreements.extend(refusal_disagreement(&output, name, kind));
    }
    assert!(disagreements.is_empty(), "autoversion decide disagrees with docs/FIXTURES.md:\n{}", disagreements.join("\n"));
}

/// `autoversion --json order` asked whether `newer` is newer than `older`:
/// the whole answer, or what the binary printed instead.
fn order(older: &str, newer: &str) -> Result<Value, String> {
    let output = autoversion(&["--json", "order", "--older", older, "--newer", newer]);
    let printed = || {
        format!("status {:?}, stdout {:?}, stderr {:?}", output.status.code(), String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
    };
    if !output.status.success() || !output.stderr.is_empty() {
        return Err(printed());
    }
    dane::from_slice(&output.stdout).map_err(|error| format!("{}: not JSON: {error}", printed()))
}

/// The answer `order` gives when `newer` is newer than `older` exactly when `is_newer`.
fn answer(older: &str, newer: &str, is_newer: bool) -> Value {
    json!({ "older": older, "newer": newer, "is_newer": if is_newer { "True" } else { "False" } })
}

fn order_answers_every_ordering_case_of_the_fixtures_newer_one_way_only() {
    let cases = fixtures();
    let mut disagreements = Vec::new();
    let mut ask = |name: &str, older: &str, newer: &str, is_newer: bool| {
        let wanted = answer(older, newer, is_newer);
        match order(older, newer) {
            Ok(answered) if answered == wanted => {}
            Ok(answered) => disagreements.push(format!("{name}: answered {answered}, the fixture says {wanted}")),
            Err(printed) => disagreements.push(format!("{name}: {printed}; the fixture says {wanted}")),
        }
    };
    for case in section(&cases, "order") {
        let (name, older, newer) = (text(case, "name"), text(case, "older"), text(case, "newer"));
        ask(name, older, newer, true);
        ask(name, newer, older, false);
    }
    for case in section(&cases, "order_equal") {
        let (name, left, right) = (text(case, "name"), text(case, "left"), text(case, "right"));
        ask(name, left, right, false);
        ask(name, right, left, false);
    }
    assert!(disagreements.is_empty(), "autoversion order disagrees with docs/FIXTURES.md:\n{}", disagreements.join("\n"));
}

#[test]
fn conformance_answers_every_classification_refusal_and_ordering_case_of_the_fixtures() {
    decide_answers_every_classification_and_refuses_every_refusal_case_of_the_fixtures();
    order_answers_every_ordering_case_of_the_fixtures_newer_one_way_only();
}
