//! `autoversion.decide`, `autoversion.check`, `autoversion.surface` and
//! `autoversion.errors`: the commands, each made of the layers it reads
//! through; `check` refuses on a step of its own, the version the product
//! declares, and `errors check` on the catalogue it holds to the standard.

use wisent_errors::{Cause, Operation};

use super::{DOCS, DOCUMENT, PLAIN, PYTHON, RULE};

pub static DECIDE: Operation = Operation {
    id: "autoversion.decide",
    entries: &["autoversion decide"],
    uses: &[&DOCUMENT, &RULE],
    summary: "classify the change between two surface documents and name the next version",
    docs: DOCS,
    causes: &[],
    warnings: &[],
};

pub static EXPECTED_VERSION_UNMADE: Cause = Cause {
    id: "expected-version-unmade",
    failed: "holding the version the product declares with --expect to the decision",
    cause: "the surface change requires another next version than the one the product declares; the decision printed on stdout names the version it requires",
    remedy: "declare the version the decision names as next, or change the candidate package's public names (or pass --breaking) so the change makes the declared one",
    test: "tests/cli/main.rs::check_reads_two_python_packages_and_refuses_a_declared_version_the_change_does_not_make",
    ..PLAIN
};

pub static CHECK: Operation = Operation {
    id: "autoversion.check",
    entries: &["autoversion check"],
    uses: &[&PYTHON, &RULE],
    summary: "read two Python packages' public names, classify the change, name the next version and hold the version the product declares to it",
    docs: DOCS,
    causes: &[&EXPECTED_VERSION_UNMADE],
    warnings: &[],
};

pub static SURFACE: Operation = Operation {
    id: "autoversion.surface",
    entries: &["autoversion surface"],
    uses: &[&PYTHON],
    summary: "print a Python package's public names: its __all__, or with --module-bindings its public module-level bindings",
    docs: DOCS,
    causes: &[],
    warnings: &[],
};

pub static CHECKOUT_UNREADABLE: Cause = Cause {
    id: "checkout-unreadable",
    failed: "listing the checkout --root names, whose tests the catalogue is held to",
    cause: "the system refused to list it: the path names no folder, a file, or a folder this user may not read",
    remedy: "name the repository's checkout with --root, a folder that exists and this user can read, by a path from the directory autoversion runs in",
    test: "tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem",
    ..PLAIN
};

pub static STANDARD_UNMET: Cause = Cause {
    id: "standard-unmet",
    failed: "holding the catalogue src/errors declares to the error standard, with the tests under the checkout --root names",
    cause: "a declaration breaks a rule of wisent-errors, a cause names a test function its file does not declare, or tests/untested-causes.json lists an entry the catalogue does not back",
    remedy: "fix each problem the refusal lists: write the test function a cause names, or list it in tests/untested-causes.json with why no local state provokes it, and remove an entry the catalogue does not back",
    test: "tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem",
    ..PLAIN
};

pub static ERRORS: Operation = Operation {
    id: "autoversion.errors",
    entries: &["autoversion errors check"],
    uses: &[],
    summary: "hold every functionality and cause src/errors declares to the error standard, each cause's test looked up under the checkout --root names",
    docs: DOCS,
    causes: &[&CHECKOUT_UNREADABLE, &STANDARD_UNMET],
    warnings: &[],
};
