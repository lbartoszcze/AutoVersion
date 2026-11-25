//! The program's `surface` and `check` reading Python packages of the case's
//! own through the built binary, one story per command: `surface` refuses
//! every module it cannot read without running it, by `__all__` and by the
//! module bindings, then reads every literal form of `__all__` and the names
//! the module bindings yield; `check` compares module bindings (a declared
//! break, the answer as lines) and refuses each package, version and
//! declared version it cannot decide on, an empty `__all__` named by its file.
//! Refusals are whole, status 1 and nothing printed, each with the cause its
//! envelope names. `surface` and `check` flag refusals, and `check` by
//! `__all__`, are tests/cli/main.rs.
//!
//! The binary reads nothing but the Python files its argv names, and never
//! imports or runs them: no HOME, no configuration, no environment, no Python
//! interpreter. Each test writes them under its own folder in
//! `CARGO_TARGET_TMPDIR`, the build's own temporary folder.

#[macro_use]
#[path = "../support/names.rs"]
mod names;

use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Output;

const REFUSED: i32 = 1;
const BINDINGS_HINT: &str = "; name the module bindings as the surface with --module-bindings if that is what the package promises";

struct Case {
    folder: PathBuf,
}

impl Case {
    fn new(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("python-{name}"));
        // failure: nothing to clear on a first run; a folder an earlier run left that cannot be removed holds only this case's files, each written over.
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Self { folder }
    }

    fn file(&self, name: &str, body: &str) -> String {
        let path = self.folder.join(name);
        std::fs::write(&path, body).unwrap();
        path.display().to_string()
    }
}

fn program(args: &[&str]) -> Output {
    std::process::Command::new(own_bin!()).args(args).output().expect("the binary runs")
}

fn answered(args: &[&str]) -> Value {
    let output = program(args);
    assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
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

/// The declared cause `surface` names when it refuses `path`.
fn surface_cause(path: &str, bindings: bool) -> String {
    let mut args = vec!["surface", "--python-init", path];
    if bindings {
        args.push("--module-bindings");
    }
    let envelope = refusal(&program(&args).stderr).1;
    assert_eq!(envelope["failure_point"], concat!(own_id!(), ".python"), "{envelope}");
    envelope["context"]["cause"].as_str().unwrap().to_owned()
}

/// `surface` refusing `path`, read by `__all__` (the hint to read the module
/// bindings instead is part of the sentence) or by its bindings.
fn surface_refused(path: &str, bindings: bool) -> (Option<i32>, String) {
    let mut args = vec!["surface", "--python-init", path];
    if bindings {
        args.push("--module-bindings");
    }
    refused(&args)
}

#[test]
fn surface_refuses_each_module_it_cannot_read_without_running_it_and_reads_its_all_or_its_bindings() {
    let case = Case::new("surface");
    let refusal = |reason: String| (Some(REFUSED), format!("refused: {reason}{BINDINGS_HINT}"));

    // A module that cannot be read or parsed is refused the same way by
    // __all__ and by its bindings, so neither offers the other.
    let missing = case.folder.join("absent.py").display().to_string();
    let cause = std::fs::read_to_string(&missing).unwrap_err();
    let unreadable = (
        Some(REFUSED),
        format!("refused: {missing}: {cause}; name the package's __init__.py, or the module that holds its public names, by a path that exists and this user can read"),
    );
    assert_eq!(surface_refused(&missing, false), unreadable);
    assert_eq!(surface_cause(&missing, false), "module-unreadable");
    assert_eq!(surface_refused(&missing, true), unreadable);
    assert_eq!(surface_cause(&missing, true), "module-unreadable");

    let unparseable = |path: &str| {
        (Some(REFUSED), format!("refused: {path}: not parseable Python, so its names cannot be read; correct the syntax error `python -m py_compile` reports for it"))
    };
    let broken = case.file("broken.py", "__all__ = [\n");
    assert_eq!(surface_refused(&broken, false), unparseable(&broken));
    assert_eq!(surface_cause(&broken, false), "module-unparseable");
    let broken_definition = case.file("broken-definition.py", "def run(:\n");
    assert_eq!(surface_refused(&broken_definition, true), unparseable(&broken_definition));
    assert_eq!(surface_cause(&broken_definition, true), "module-unparseable");

    let undeclared = case.file("undeclared.py", "def a():\n    pass\n");
    assert_eq!(
        surface_refused(&undeclared, false),
        refusal(format!("{undeclared}: no __all__ found. A package without one has no declared public surface, so a release cannot be classified from it — declare __all__, or supply a surface the product extracts itself"))
    );
    assert_eq!(surface_cause(&undeclared, false), "all-missing");

    let computed = case.file("computed.py", "__all__ = names()\n");
    assert_eq!(
        surface_refused(&computed, false),
        refusal(format!("{computed}: __all__ is not a literal list, tuple or set, so its contents cannot be read without executing the module"))
    );
    assert_eq!(surface_cause(&computed, false), "all-not-literal");

    for (name, body) in [("appended.py", "__all__ = [\"a\"]\n__all__.append(\"b\")\n"), ("aliased.py", "__all__ = [\"a\"]\nnames = __all__\n"), ("deleted.py", "__all__ = [\"a\"]\ndel __all__\n")] {
        let path = case.file(name, body);
        assert_eq!(
            surface_refused(&path, false),
            refusal(format!("{path}: __all__ is referenced outside a literal assignment; mutation, deletion or aliasing requires a product-extracted surface")),
            "{name}"
        );
        assert_eq!(surface_cause(&path, false), "all-referenced", "{name}");
    }

    for (name, body) in [("conditional.py", "import sys\nif sys.version_info >= (3, 12):\n    __all__ = [\"a\"]\n"), ("augmented.py", "__all__ = [\"a\"]\n__all__ += [\"b\"]\n")] {
        let path = case.file(name, body);
        assert_eq!(
            surface_refused(&path, false),
            refusal(format!("{path}: __all__ must be a direct module-level literal assignment; conditional or augmented assignments require a product-extracted surface")),
            "{name}"
        );
        assert_eq!(surface_cause(&path, false), "all-not-direct", "{name}");
    }

    for (name, body, entry) in [("named.py", "__all__ = [\"a\", helper]\n", "helper"), ("formatted.py", "__all__ = [f\"a\"]\n", "f\"a\""), ("bytes.py", "__all__ = (b\"a\",)\n", "b\"a\"")] {
        let path = case.file(name, body);
        assert_eq!(
            surface_refused(&path, false),
            refusal(format!("{path}: __all__ contains {entry}, which is not a string literal; write each public name as a plain string such as \"name\", with no b, f or t prefix, interpolation or escape")),
            "{name}"
        );
        assert_eq!(surface_cause(&path, false), "entry-not-string", "{name}");
    }

    let private = case.file("private.py", "import os\n_cache = {}\n\ndef _helper():\n    pass\n");
    assert_eq!(
        surface_refused(&private, true),
        (Some(REFUSED), format!("refused: {private}: no public names found, with or without __all__: every module-level definition, assignment and re-export begins with an underscore or is a plain import; declare __all__, or point at the module that holds the package's public names"))
    );
    assert_eq!(surface_cause(&private, true), "no-public-names");

    let set = case.file("set.py", "__all__ = {\"a\"}\n");
    assert_eq!(answered(&["surface", "--python-init", &set]), json!({"surface": ["a"]}));
    let bare = case.file("bare.py", "__all__ = \"a\", \"b\"  # the names\n");
    assert_eq!(answered(&["--json", "surface", "--python-init", &bare]), json!({"surface": ["a", "b"]}));
    let commented = case.file("commented.py", "__all__ = [\n    \"a\",  # first\n    'b',\n]\n\ndef helper():\n    __all__ = [\"inside\"]\n");
    assert_eq!(answered(&["surface", "--python-init", &commented, "--json"]), json!({"surface": ["a", "b"]}), "a comment is not an entry and a function body is not module scope");
    let reassigned = case.file("reassigned.py", "__all__ = [\"old\"]\n__all__ = [\"new\"]\n");
    assert_eq!(answered(&["surface", "--python-init", &reassigned]), json!({"surface": ["new"]}), "the last module-level assignment holds");

    let module = case.file(
        "module.py",
        "from pkg import helper as public_helper, _private\nimport json\n\n@decorated\nclass Engine:\n    inner = 1\n\nFIRST = SECOND = 2\n\ndef run():\n    nested = 3\n\n_hidden = 4\n",
    );
    assert_eq!(
        answered(&["surface", "--python-init", &module, "--module-bindings"]),
        json!({"surface": ["public_helper", "Engine", "FIRST", "SECOND", "run"], "source": "module bindings"}),
        "in source order, once each"
    );
}

#[test]
fn check_compares_module_bindings_or_refuses_each_package_and_version_it_cannot_decide_on() {
    let case = Case::new("check");
    let published = case.file("published.py", "def a():\n    pass\n\ndef b():\n    pass\n");
    let candidate = case.file("candidate.py", "def a():\n    pass\n\ndef b():\n    pass\n\ndef c():\n    pass\n");
    let check = |more: &[&str]| {
        let mut args = vec!["check", "--current", "1.2.3", "--published-init", published.as_str(), "--candidate-init", candidate.as_str()];
        args.extend(more);
        program(&args)
    };

    let bindings = check(&["--module-bindings", "--json"]);
    assert!(bindings.status.success(), "{}", String::from_utf8_lossy(&bindings.stderr));
    assert_eq!(
        serde_json::from_slice::<Value>(&bindings.stdout).unwrap(),
        json!({"current": "1.2.3", "change": "additive", "next": "1.3.0", "removed": [], "added": ["c"], "surface": "module bindings"})
    );

    let declared = check(&["--module-bindings", "--breaking", "--expect", "2.0.0"]);
    assert_eq!(declared.status.code(), Some(0), "{}", String::from_utf8_lossy(&declared.stderr));
    assert_eq!(
        String::from_utf8(declared.stdout).unwrap(),
        "current: 1.2.3\nchange: breaking\nnext: 2.0.0\nadded: c\nsurface: module bindings\n",
        "a declaration escalates an additive change; a field that holds nothing is not printed"
    );

    let undeclared = check(&[]);
    assert_eq!(
        (undeclared.status.code(), refusal(&undeclared.stderr).0),
        (
            Some(REFUSED),
            format!("refused: {published}: no __all__ found. A package without one has no declared public surface, so a release cannot be classified from it — declare __all__, or supply a surface the product extracts itself{BINDINGS_HINT}")
        ),
        "a package read by __all__ is never read by its bindings instead"
    );
    assert!(undeclared.stdout.is_empty());

    let wrong = check(&["--module-bindings", "--expect", "1.2.4"]);
    assert_eq!(wrong.status.code(), Some(REFUSED));
    assert_eq!(String::from_utf8(wrong.stdout).unwrap(), "current: 1.2.3\nchange: additive\nnext: 1.3.0\nadded: c\nsurface: module bindings\n", "the decision is printed before the declared version is refused");
    assert_eq!(refusal(&wrong.stderr).0, "refused: the surface change requires 1.3.0, but the product declares 1.2.4");
    let unversioned = check(&["--module-bindings", "--expect", "1.x"]);
    assert_eq!(
        (unversioned.status.code(), refusal(&unversioned.stderr).0),
        (Some(REFUSED), "refused: the surface change requires 1.3.0, but the product declares 1.x".to_owned()),
        "a declared version that is no version is never the one the change makes"
    );

    // Each package refused before anything is decided: nothing is printed.
    let compare = |published: &str, candidate: &str, current: &str| {
        let output = program(&["check", "--current", current, "--published-init", published, "--candidate-init", candidate, "--module-bindings"]);
        assert!(output.stdout.is_empty(), "{}", String::from_utf8_lossy(&output.stdout));
        let (sentence, envelope) = refusal(&output.stderr);
        (output.status.code(), sentence, envelope["context"]["cause"].as_str().unwrap().to_owned())
    };
    let missing = case.folder.join("absent.py").display().to_string();
    let cause = std::fs::read_to_string(&missing).unwrap_err();
    let unreadable = format!("refused: {missing}: {cause}; name the package's __init__.py, or the module that holds its public names, by a path that exists and this user can read");
    assert_eq!(compare(&missing, &candidate, "1.2.3"), (Some(REFUSED), unreadable.clone(), "module-unreadable".to_owned()));
    assert_eq!(compare(&published, &missing, "1.2.3"), (Some(REFUSED), unreadable, "module-unreadable".to_owned()));
    let broken = case.file("broken.py", "def c(:\n");
    assert_eq!(
        compare(&published, &broken, "1.2.3"),
        (
            Some(REFUSED),
            format!("refused: {broken}: not parseable Python, so its names cannot be read; correct the syntax error `python -m py_compile` reports for it"),
            "module-unparseable".to_owned()
        )
    );
    let private = case.file("private.py", "_hidden = 1\n");
    assert_eq!(
        compare(&published, &private, "1.2.3"),
        (
            Some(REFUSED),
            format!("refused: {private}: no public names found, with or without __all__: every module-level definition, assignment and re-export begins with an underscore or is a plain import; declare __all__, or point at the module that holds the package's public names"),
            "no-public-names".to_owned()
        )
    );
    assert_eq!(
        compare(&published, &candidate, "v1"),
        (Some(REFUSED), "refused: \"v1\" is not a major.minor.patch triple, so there is no slot to advance; name the next version explicitly".to_owned(), "not-a-triple".to_owned())
    );
    assert_eq!(
        compare(&published, &candidate, "1.x.3"),
        (
            Some(REFUSED),
            "refused: \"1.x.3\" is not numeric in every slot (slot \"x\" is not all digits), so advancing it would invent an ordering; name the next version explicitly".to_owned(),
            "not-numeric".to_owned()
        )
    );

    // An __all__ that holds no name is read, and the rule refuses the empty surface naming its file.
    let declared_a = case.file("declared-a.py", "__all__ = [\"a\"]\n");
    let emptied = case.file("emptied.py", "__all__ = []\n");
    let output = program(&["check", "--current", "1.2.3", "--published-init", &declared_a, "--candidate-init", &emptied]);
    assert!(output.stdout.is_empty(), "{}", String::from_utf8_lossy(&output.stdout));
    let (sentence, envelope) = refusal(&output.stderr);
    assert_eq!(
        (output.status.code(), sentence, envelope["failure_point"].as_str(), envelope["context"]["cause"].as_str()),
        (
            Some(REFUSED),
            format!("refused: {emptied}: the candidate surface is empty, which is far more likely to be a broken extractor than a product that promises nothing; correct the surface extraction so it lists the product's public names"),
            Some(concat!(own_id!(), ".rule")),
            Some("empty-surface")
        )
    );
}
