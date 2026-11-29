# Changelog

## Unreleased

- An entry of `tests/untested-causes.json` must say what a test of it needs
  (`needs`: the real component a test lacks, or null when only corrupted
  state, a hand edit, an OS or hardware fault or a defect of the program
  reaches it); `autoversion errors check` refuses one without it and answers
  `untested_debt`, the register of the causes that wait on a real component,
  on every passing run (the list holds none today).

- `wisent-errors` is required by version `2.6` (`version = "2.6"` in Cargo.toml) instead of `1.0.0`, which its `2.6.x` tags do not meet.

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
  `standard-unmet`, status 1, listing every problem. The check no longer
  runs as a `#[cfg(test)]` module inside `src/errors/check.rs`;
  tests/errors/main.rs drives the command. `errors` without `check`, or with
  another verb, is `command-refused` with the usage, status 2.
