# Design

## Context

- `oxlintrc.json` of `code-checks` at a2bd113 names `no-bare-number` and `no-schema-of-a-bare-number` as `error`. At 24a7cb5 it named neither.
- The two lines of this repository were written for the time before that. The design of the unit `turn-on-the-rules-on-a-bare-number` says that they can go when the settings of `code-checks` turn the rules on, and that the `overrides` stay.
- The level of the design levels of Home that this change touches is Code.

### What the move of the submodule asked for

After the move alone, `find-changed-values.ts` ended with 0 and said that no file of `values/` that stood before changed. The lint, the format, the types, the search for comments and the check of the workflows ended with 0. Nothing was mended.

The move also brings the reading of Scheme files to the search for comments, and a lint of Scheme that no step here runs. The repository holds no such file.

## Decisions

### The settings of the root name no rule outside their overrides

- Reason: a rule that both files name is changed in two places. With the lines gone, a change of the two rules in `code-checks` reaches this repository with the next move of the submodule.
- Rejected: the lines stay as a guard against a release that turns the rules off. The tests that lint a new file with a declared number and with a schema of a number fail on such a release, and they do so at the move.
- Cost: the two rules are on only as long as the settings of `code-checks` say so. With the submodule put back to 24a7cb5, three tests of `tests/scripts/checks.rs` failed.

### The three scripts stay left out by their names

- An override of the file that extends wins over the `rules` of the file that is extended. The test that lints a text in the place of each of the three scripts passed with the rules on in the settings of `code-checks` alone.

## Code level

| Question | Decision |
| --- | --- |
| The responsibility of a function or a module | No code of the tool changes. `tests/scripts/settings.rs` reads the settings, `tests/scripts/checks.rs` runs the lint |
| External values | `.oxlintrc.json` is read by the tests into a type that refuses a key that it does not name, so a `rules` that comes back fails the test |

## How it is tested

- `cargo test --test scripts` holds each scenario of the delta.
- The scripts that the build writes were compared, byte for byte, before and after the change. The build script was made to run again by a new time on `src/page/reader.ts`.

## Scenario review

The run searched 1 requirement with 8 scenarios. It returned 10 clauses, 2 of them shown in part, and 1 behavior.

Ended: 2026-12-22T12:10:38Z

Cut:

- Reworded: "The lint of the scripts takes the settings of `code-checks` and turns two of its rules on" is now "The lint of the scripts takes the settings of `code-checks`", because those settings turn the two rules on. Its scenario "The settings of the lint" asks for no key `rules`.
- Not written: a scenario that the two rules are on. "The lint reports a number without a kind" of the main spec shows it by a run of the lint.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The lint reads each TypeScript file outside the ignored folders, for a folder under `tests` that holds no script | The requirement | "A file outside the folders of the scripts" names `tests/scripts` too |

Asked:

- none

Dropped:

- Which rules are on is what the settings of `code-checks` say, for another rule that an entry of the `overrides` turns off: "The files that the settings leave out" of the requirement "The three scripts are left out of the rule on a declared number" rejects such an entry.
- The two rules are off because the settings of `code-checks` leave them off: "A new file with a declared number" and "A new file with a schema of a number" of the requirement "The lint reports a number without a kind" reject it.

Not searched: the words that this review added to "A file outside the folders of the scripts".
