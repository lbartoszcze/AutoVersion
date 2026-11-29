# The error catalogue held to the error standard

## Behaviour
`autoversion errors check --root DIR` holds every functionality and cause the program declares (`src/errors`) to the wisent-errors standard, and checks each cause's test against the checkout at `DIR`. A cause names the real test that provokes it, a function of that name in the file it names. A test no local state can provoke is listed, with why, in `tests/untested-causes.json`, and that list is held to the catalogue too. The answer is the counts and the untested debt when nothing breaks, else every problem, each named. Written from `src/errors/check.rs` and `src/errors/commands.rs` as the code stood on 2026-11-29.

## Participants
- the caller: a developer or a gate, naming the checkout with `--root`.
- the catalogue: the functionalities and causes `src/errors` declares.
- the checkout: the test files and the untested-causes list under `--root`.

## Transitions
### hold-catalogue
From `asked` to `answered` when `errors check --root DIR` runs (`errors::check::problems`).
- outcome `held`: no declaration breaks a rule, every cause's test function is written under the root or listed as untested, and the list names only what the catalogue backs; the counts of functionalities and causes and the untested debt are printed (with `--json`, as one object with `problems: []`); cause `success`; test `tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem`
- outcome `test-unwritten`: a cause names a test function its file does not declare and the list does not hold it; each such cause is named with its file and test; cause `standard-unmet`; test `tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem`
- outcome `list-unshaped`: `tests/untested-causes.json` is not a list of `{operation, cause, test, why, needs}`, or an entry holds another key; the list is named with what it holds; cause `standard-unmet`; test `tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem`
- outcome `list-unbacked`: an entry names a cause nobody declares, a test already written, or another test than its cause names; each entry is named; cause `standard-unmet`; test `tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem`

## Class questions
### outcome-completeness
Holding lists the one success and every problem the check reads: a test not written, a list out of shape, an entry the catalogue does not back. A declaration that breaks a rule of wisent-errors is reported by the same refusal, `standard-unmet`, with the rule wisent-errors names. Left behind: nothing; the check writes no file.

### human-in-flow
not applicable: no person is waited on; the caller is a developer's or a gate's command line.

### every-variant
The one command, `errors check`, with and without `--json`; `--root` names any checkout, this one or a copy that breaks it, as the test does.
