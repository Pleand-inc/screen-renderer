# Design

## Context

- `code-checks` at 24a7cb5 holds the frame `kindOf` and the kinds that it makes, in `values/`. A kind is made and taken off by functions that run, `of` and `plain`. Its two rules are off in `oxlintrc.json`, whose settings this repository takes.
- `build.rs` reads three scripts, takes the types out of each text by itself and writes one file for each. It reads no file that a script imports and joins none.
- `src/page/mod.rs` gives the text of `reader.js` with a call behind it, and that of `same_for_both_builds.js` inside a block, to the engine as a script and not as a module. `tests/screens/engine.rs` gives `what-appears.js` to `osascript`. Every call of the reader sends its text again.
- The levels of the design levels of Home that this change touches are Code and Architecture.

### What the move of the submodule asked for

After the move alone, `find-changed-values.ts` ended with 0 and said that no file of `values/` that stood before changed. The lint, the format, the types, the search for comments and the check of the workflows ended with 0. Nothing was mended.

### The trial

The build script of this branch was run on the three scripts with lines added to them, and the results were given to V8, to `osascript` and, for the reader, to the engine through the tests that draw pages:

| What was added to each script | What the build wrote | What ran it |
| --- | --- | --- |
| `import { place } from "code-checks/values/places"` and a call of it | The import stays | V8, the engine and `osascript` end with a `SyntaxError`. No screen could be compared |
| `import type { Place } from …` | The import goes, and `export {}` is added at the end | V8 and `osascript` end with a `SyntaxError` |
| `type Place = import("code-checks/values/places").Place` | The same bytes as without it | Runs |
| The texts of `values/sets.ts`, `kind.ts` and `places.ts` without their imports and exports, joined in one block with the reader, whose `elementAt` takes its place through the kind | One script of 22,490 bytes in place of 19,985 | 34 tests of `pictures` and `materials` that draw pages pass |

The third row gives a script the type of a kind and no way to use it: the type check then refuses `startOfTheRun + …`, `list[place]` and `{ from: 1 }`, because a value of a kind is made by `of` and read by `plain` alone, and the lint refuses an assertion that names a type.

## Decisions

### The three scripts are left out of the rule on a declared number, by their names

- Reason: with the build as it is, a script that uses a kind does not run, as the first two rows of the trial show, and the type alone cannot be used, as the third shows.
- Rejected: a frame of its own in each script, with a guard such as `(value: unknown): value is Place`. The frame of `code-checks` would stand three times, and a change there would have to be followed in each.
- Rejected: a type taken from the browser, such as `DOMPoint["x"]`, in place of `number`. The rule is silent then, and two such numbers are still given for each other.
- Rejected: a pattern such as `src/page/**`. A file that is added there later would be left out without a decision.
- Cost: all 29 places stay bare, in the only files of today that declare a number. In these files a place in the list of read elements that is given for a place in the list of pressed ones is not reported.

### The build stays as it is

- For a script to use a kind, the build would have to join the files of `values/` into it: read what a script imports, take the imports and exports away, and put the whole into a block, since the reader is run many times in one page and a second declaration of a name at the top of a script is refused. The build would then read the submodule, which it does not today and which `Cargo.toml` leaves out of the package.
- Reason: a change of how the scripts are built is a unit of its own, for what the tool holds and for how it is installed, and the rules can be on without it.
- Rejected: the joining in this unit, on the ground of the fourth row of the trial. That row shows that it can work on this computer. The time of a comparison, an install from the address of the repository and the kinds of the two other scripts were not tried.

### The settings of the root turn the rules on

- `.oxlintrc.json` names both rules under `rules` and the three files under `overrides`. When the settings of `code-checks` turn the rules on, the `rules` say the same twice and can go, and the `overrides` stay.
- Rejected: to wait for those settings. The three files would then fail the lint at the move of the submodule that brings them.
- The tests read what this file holds and do not compare it with the settings of `code-checks`, so they pass before and after that change.

### No path to the kinds is declared

- `tsconfig.json` gets no `paths` for `code-checks/values/…`, so the type check and the lint refuse a script that imports a kind.
- Reason: the build leaves the import in the script and ends well, and the engine then refuses the script at the first page. Without the path the fault is found before that.
- Rejected: the path declared ahead for a later file. A script of a page that imports a kind would pass each check of the scripts and draw nothing.
- Cost: a change that lets a script use a kind has to declare the path too.

## Code level

| Question | Decision |
| --- | --- |
| The responsibility of a function or a module | No code of the tool changes. `tests/scripts/settings.rs` reads the settings, `tests/scripts/checks.rs` runs the lint |
| External values | `.oxlintrc.json` is read by the tests into a type that refuses a key that it does not name |

## Architecture level

| Question | Decision |
| --- | --- |
| Who owns each rule | `code-checks` owns what the two rules report. `.oxlintrc.json` owns that they are on here and where they are not |
| What is compatible and what changed | The binary holds the same text of the scripts |

## How it is tested

- Each scenario of the delta has a test of `cargo test --test scripts`. "A number in each of the three scripts" runs the lint in a folder that holds the settings of the root, a link to `code-checks` and three texts at the paths of the scripts.
- The scripts that the build writes are compared, byte for byte, with those of the base of the branch.

## Scenario review

The run searched 3 requirements with 12 scenarios. It returned 18 clauses, 4 of them shown in part, and 2 behaviors.

Ended: 2026-12-22T11:32:08Z

Cut:

- "The lint of the scripts takes the settings of `code-checks` and turns two of its rules on": what the two rules report and which files are left out are two requirements of their own, since each can change while the settings stay.
- "The lint reports a number without a kind": one scenario for each of the two rules, and the places of a new file in one scenario, since the requirement treats them alike.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The lint reads each TypeScript file outside the ignored folders, for a folder that holds no script | The requirement | "A file outside the folders of the scripts" names `src` too |
| The one exception is that of the three scripts, for a file in such a folder | The requirement | "A new file with a declared number" and "A new file with a schema of a number" name `src` too |
| A new script that gives its number a kind by an import | The decision "No path to the kinds is declared" | Requirement "A script that imports a kind is refused by the type check" |

Asked:

- none

Dropped:

- The other places of a declared `number` and the other schemas of zod, such as `zod.number()`, which the rule does not find: the requirement says now that `code-checks` owns what each of the two rules finds, and names one example of each.
- A number that TypeScript infers, such as that of `place = 0`, is not reported: allowed. The proposal had promised a report for every declared number and says now that an inferred one is not reported.

Not searched: the requirement "A script that imports a kind is refused by the type check" and the sentences that this review changed.
