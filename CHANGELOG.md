# Changelog

## Unreleased

- `pakiety.json`, the plan Stado's `kompilator --package-dir .` builds from,
  sits beside `Cargo.toml` and `Cargo.lock`, which a Cargo consumer and
  `kompilator --manifest-path Cargo.toml` still read: it plans the same
  package, features and test targets, and `wisent-errors` at `2.6.38`, the
  version its `2.6.x` tags carry. `Cargo.toml` asks `wisent-errors`
  `1.0.0`, the version the repository's own `rust/Cargo.toml` declares and
  the only one a Cargo manifest can be held to. `.wisent-release.json`
  declares `wisent-ai/wisent-errors` a test source, so a fleet host's gates
  build the plan with that repository's checkout beside this one.

- Every refusal of `autoversion` is a wisent-errors cause `src/errors`
  declares: the product (`autoversion`: a command or flag the invocation
  gets wrong), the commands (`autoversion.check`: a declared version the
  surface change does not make; `autoversion.decide` and
  `autoversion.surface` refuse only through what they use) and the layers
  they run (`autoversion.document`, the surface documents `decide` reads;
  `autoversion.python`, a package's `__all__` or module bindings;
  `autoversion.rule`, one cause per refusal kind of docs/FIXTURES.md). The
  binary prints the sentence it always printed, `refused: …` or
  `autoversion: error: …` with the usage, then the envelope on one JSON line,
  and exits as before (2 for the invocation, 1 for every other); stdout is
  unchanged. `autoversion::surfaces::SurfaceError` names which reading it
  refused (`refusal`, a `SurfaceRefusal`) beside its `message`. The
  envelope's dependency is the `cli` feature, the binary's, on by default;
  `default-features = false` still takes the rule with serde_json alone.
  The tests read the refusal before the envelope and check the cause it
  names, and the README lists every cause under Refusals.
- `autoversion [--json] errors check --root DIR` holds the catalogue
  `src/errors` declares to the wisent-errors standard, each cause's test
  looked up under DIR and `tests/untested-causes.json` held to the
  catalogue: it answers with `functionalities` and `causes` (and an empty
  `problems` under `--json`), or refuses with `autoversion.errors`'
  `standard-unmet`, status 1, listing every problem. A `--root` that is no
  folder this user can list is refused first, as `checkout-unreadable`,
  status 1, naming the path and the system's answer, rather than read as a
  checkout whose every cause lacks its test. The check no longer runs as a
  `#[cfg(test)]` module inside `src/errors/check.rs`; tests/errors/main.rs
  drives the command. `errors` without `check`, or with another verb, is
  `command-refused` with the usage, status 2.
- A refusal names what fixes it where its sentence did not: an empty surface
  (`autoversion::decide`'s `RuleError::EmptySurface`) ends `; correct the
  surface extraction so it lists the product's public names`, and
  `decide` and `check` put the file it was read from before it (the
  published one when both are empty); a surface document `decide` cannot
  read ends `; name a surface file that exists and this user can read`; a
  Python module `surface` or `check` cannot read ends `; name the package's
  __init__.py, or the module that holds its public names, by a path that
  exists and this user can read`. A module that cannot be read or parsed is
  no longer offered `--module-bindings`, which refuses it the same way;
  `surfaces::python_surface` offers it only for a refusal of `__all__`
  itself.
