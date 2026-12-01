//! What every test of tests/cli/main.rs runs the built binary through: the
//! case folder its files are written to, the run itself, and how an answer,
//! a refusal and the usage refusal are read.

use crate::names;
use dane::{Value, json};
use std::path::PathBuf;
use std::process::Output;

// A refusal ends as a failure, as Bash declares it:
// https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
pub const REFUSED: i32 = 1;
// The usage refusal ends as incorrect usage, as Bash declares it:
// https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
const USAGE_STATUS: i32 = 2;
pub const USAGE: &str = concat!(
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

pub struct Case {
    pub root: PathBuf,
}

impl Case {
    pub fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{name}"));
        // Nothing to clear on a first run; a folder an earlier run left that
        // cannot be cleared fails the case naming it.
        match std::fs::remove_dir_all(&root) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("the folder an earlier run left at {} cannot be cleared: {error}", root.display()),
        }
        std::fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    pub fn file(&self, name: &str, body: &str) -> String {
        let path = self.root.join(name);
        std::fs::write(&path, body).unwrap();
        path.display().to_string()
    }

    pub fn surface(&self, name: &str, names: &[&str]) -> String {
        self.file(name, &json!({"surface": names}).to_string())
    }
}

pub fn run(args: &[&str]) -> Output {
    std::process::Command::new(crate::own_bin!()).args(args).output().expect("the binary runs")
}

pub fn answered(args: &[&str]) -> Value {
    let output = run(args);
    assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    dane::from_slice(&output.stdout).unwrap()
}

/// The status and the refusal of a refused run, which printed nothing.
pub fn refused(args: &[&str]) -> (Option<i32>, String) {
    let output = run(args);
    assert!(output.stdout.is_empty(), "{args:?} printed {}", String::from_utf8_lossy(&output.stdout));
    (output.status.code(), refusal(&output.stderr).0)
}

/// What a refusal printed on stderr: the sentence it has always printed, and
/// the envelope on the line after it, which names a functionality of the
/// program, its code, the remedy and the declared cause.
pub fn refusal(stderr: &[u8]) -> (String, Value) {
    let text = String::from_utf8(stderr.to_vec()).unwrap();
    let Some((sentence, line)) = text.trim_end().rsplit_once('\n') else {
        panic!("no envelope follows the refusal: {text}");
    };
    let envelope: Value = dane::from_str(line).unwrap();
    assert!(envelope["failure_point"].as_str().is_some_and(|point| point.starts_with(names::PROGRAM)), "{envelope}");
    assert!(envelope["error_code"].is_string() && envelope["remedy"].is_string() && envelope["context"]["cause"].is_string(), "{envelope}");
    (sentence.to_owned(), envelope)
}

pub fn usage(reason: &str) -> (Option<i32>, String) {
    (Some(USAGE_STATUS), format!("{}: error: {reason}\n{USAGE}", names::PROGRAM))
}
