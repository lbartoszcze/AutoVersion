# The error catalogue held to the error standard

## Behaviour
`autoversion errors check --root DIR` holds every functionality and cause the program declares (`src/errors`) to the wisent-errors standard, and checks each cause's test against the checkout at `DIR`. A cause names the real test that provokes it, a function of that name in the file it names. A test no local state can provoke is listed, with why, in `tests/untested-causes.json`, and that list is held to the catalogue too. The answer is the counts and the untested debt when nothing breaks, else every problem, each named. Written from `src/errors/check.rs` and `src/errors/commands.rs`.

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
- outcome `file-unreadable`: the untested-causes list or a test file a cause names exists and cannot be read; the file is named with the reading error, and a list that is absent is read as empty; cause `standard-unmet`; test `tests/errors/main.rs::errors_check_holds_the_catalogue_to_the_standard_or_names_every_problem`

## Class questions
### outcome-completeness
Holding lists the one success and every problem the check reads: a test not written, a list out of shape, an entry the catalogue does not back, a file that cannot be read. A declaration that breaks a rule of wisent-errors is reported by the same refusal, `standard-unmet`, with the rule wisent-errors names. Left behind: nothing; the check writes no file and holds no lock, so a process killed mid-way leaves nothing to remove.

The other failure kinds of rule 4 do not arise, each for its reason: expiry, as the check waits on nothing and holds nothing that lapses; an unreachable participant, as its participants are the binary's own catalogue and files on the local disk, whose failure to read is `file-unreadable`; cancellation, as a killed or interrupted check printed no answer and changed nothing, and running it again is the whole recovery; a concurrent change, as each file is read once and the answer is about the files as read, so a checkout edited during the check is checked again by the next run, never half-written by this one; nothing left to act on, as the check acts on nothing.

### human-in-flow
not applicable: no person is waited on; the caller is a developer's or a gate's command line.

### every-variant
The one command, `errors check`, with and without `--json`; `--root` names any checkout, this one or a copy that breaks it, as the test does. Every functionality and cause `src/errors` declares is read from the catalogue (`errors::OPERATIONS`), none named in the check.

### identity-model
not applicable: the check reads files of one checkout and acts for no identity, login or account.

### impossibility-after-attempt
not applicable: the check states nothing as impossible; a cause whose test no local state provokes is listed by the developer in `tests/untested-causes.json` with why, and the check holds that list to the catalogue.

### user-alternative-path
The caller chooses the checkout (`--root`) and the output (`--json` or lines); there is no other path to choose.

### observability
Nothing is logged; the answer is the output. A held catalogue prints the counts and the untested debt; each problem is one line naming what failed (the cause and its file and test, the list and what it holds, the entry, or the file and its reading error) and what fixes it (write the test, or list it with why), under the refusal `standard-unmet`.

## Decisions
- `absent-list-empty` [taken-by-session 2026-11-29] An absent `tests/untested-causes.json` is read as an empty list, not refused. Why: a checkout whose every cause has its test written needs no list, and the code reads it so (`errors::check::untested`).
