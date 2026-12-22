# Design

## Context

- `src/page/mod.rs` takes `reader.js` and `same_for_both_builds.js` with `include_str!` and gives their text to the engine. `tests/screens/engine.rs` gives the path of `tests/screens/what-appears.js` to `osascript -l JavaScript` on macOS.
- The tool is installed with `cargo install --locked --git`, and its build needs Rust alone. `Cargo.toml` names six crates and `Cargo.lock` 33.
- The job `check` installs the packages of `code-checks`, among them Oxlint 1.96.0, Oxfmt 0.81.0 and `tsrs` 7.1.0-rc.1, for the search for comments and the check of the workflows. The repository has no `package.json`.
- Read on 2026-12-21 with `code-checks` at deda311: 525 findings of Oxlint in the three scripts, 517 of them `no-unsafe-*`. `oxlint`, run at the root, finds its program that reads types only with `code-checks/node_modules/.bin` on the path; without it it ends with "Failed to find type-aware linter executable".
- The engine 159.0.8154.112 left a script with a type annotation unrun, and `osascript -l JavaScript` ended with a `SyntaxError` on one.
- The levels of design that this change touches are the code, for the function that takes the types out, and the architecture, for what the build depends on.

## Decisions

### The scripts are TypeScript, and no JavaScript file stays

Reason: the rules `no-unsafe-*` are 517 of the 525 findings and need types to pass. The settings of `code-checks` stay as they are.

Dropped: JavaScript with the rules `no-unsafe-*` off in this repository. JavaScript with no check.

### The build script takes the types out with the crates of Oxc

`build.rs` reads the three scripts, turns each into JavaScript and writes it into `OUT_DIR`. The crates are build dependencies: `oxc_allocator`, `oxc_parser`, `oxc_span`, `oxc_semantic`, `oxc_transformer` and `oxc_codegen`. Tried on 2026-12-21 with version 0.163.0: `const count = (items: readonly string[]): number => items.length;` became `const count = (items) => items.length;`.

Reason: one source for each script, and a build that needs Rust alone, so `cargo install --locked --git` stays the way to install.

Cost: the lock file names 137 crates in place of 33. A first build without optimization of a trial program with these six crates took 83 s, 57 s of them of the processor, on a machine of 10 cores whose load average was between 25 and 54. A release build with these six was not measured.

Dropped:

- The `.ts` as the source with a `.js` beside it that is committed and that CI compares. No crate is added; a `.js` file stays in the repository.
- `swc_ts_fast_strip` 62.0.0, which locks 144 crates.
- Node at the build, which `cargo install` does not have.

### The function that takes the types out is a file of its own, and the tests run the build script

`build/without_types.rs` holds one function from the text of a script to the JavaScript or a refusal, and `build.rs` holds it as a module.

- Input: the text. Result: the JavaScript. Error: which of three steps refused it, the parser, the check of `oxc_semantic` or the transformer, and what that step said. It changes no state.
- `build.rs` reads the files, calls the function, writes the results and names each source to cargo with `rerun-if-changed`. A refusal ends the build script with the path of the script and that text, and cargo ends the build with it.
- The build script tells cargo its own path as `BUILD_SCRIPT`. A test runs that program in a folder with scripts of its own, so the crates of Oxc are built once and are no dependencies of the tests.

Dropped: the six crates as dependencies of the tests, which cargo would build a second time.

### Each script of the page is whole statements, and `mod.rs` writes its own statement beside them

`mod.rs` joined `.<call>` to the text of `reader.js` and `(<the time>)` to that of `same_for_both_builds.js`, each of which was one expression. Tried on 2026-12-21 on the two files as they were: the code generator takes the outer parentheses of `reader.js` away and ends both texts with a semicolon, so `.<call>` after the first is a `SyntaxError`, and `(<the time>)` after the second is a statement of its own: the function is not called, no error is given, and the clock of the page stays the true one.

- `reader.ts` sets `window.reader`, and `mod.rs` writes `window.reader.<call>` after it.
- `same_for_both_builds.ts` calls itself and reads the constant `startOfTheRun`, which it declares and does not set. `mod.rs` writes `{ const startOfTheRun = <the time>; <the script> }`. The block keeps the name out of the page.

Dropped: parentheses around the built text without its last semicolon. It rests on how the code generator ends a text, and Oxlint reports a function that no code of the script calls.

### What the fixes of the findings changed in the scripts

- A place that no element has, such as a number past the end of the list, ends in an error with a sentence in place of a `TypeError`. The Rust code reads both as a failure of the script.
- The style sheet that hides the caret is held inside the reader and not on the window.
- A date that is made through the clock of the run is made with what called it. The special case for the clock itself went: the date has the same prototype without it. Run on 2026-12-21 in Node 26.15.1, the script before and after gave the same 219 lines for dates, their formats, `Temporal`, `Math.random` and `crypto`, and put none of its names on the global object.
- `src/page/window.d.ts` declares `window.reader`. It holds types alone and is no script.

### The checks run with the packages of `code-checks`, and the repository gets no `package.json`

Each check is a command at the root with `code-checks/node_modules/.bin` first on the path. The settings are `.oxlintrc.json`, `.oxfmtrc.json` and `tsconfig.json` at the root.

Reason: the job already installs those packages, and a `package.json` would bring a second lock file for the same versions.

Cost: the commands of the README and of the job carry the path.

### The names of macOS that `what-appears.ts` uses are declared in the script

`ObjC` and `$` come from `osascript`, and no package of npm that `code-checks` installs holds their types. The script declares, with `declare const`, the parts that it uses.

`osascript` calls the function `run`, which no code of the script calls, so Oxlint reports it as unused. The script sets it with `Object.assign(globalThis, { run: … })`. Tried on 2026-12-21: `osascript` calls it with the arguments of the command, as it calls a declared one.

### A script that an engine would refuse before it runs is refused by the build

The function gives the program to the check of `oxc_semantic` for such errors, next to the parser. Tried on 2026-12-21: the parser alone lets `const a = 1; const a = 2;` through, and with that check it is refused; the three scripts as they are pass.

Reason: without it the build ends well and each run of the tool fails at its first page.

### The tests of the checks are tests of `cargo test`

`tests/scripts` holds them, as a test program of its own. A test reads a settings file, or writes a sample file into a folder of its own in the repository, runs the check at the root and removes the folder. The tests that run a check take turns by the lock of a file.

Reason: the repository runs one kind of test, and CI installs the packages of `code-checks` before `cargo test`.

Cost: `cargo test` now needs the packages of `code-checks` installed, which the section "Working on it" of the README already asks for.

## Risks

- A finding is fixed in code that the engine runs in every page. The tests with the engine, which draw pages written for each scenario of `pictures` and `materials`, are the check that the scripts do what they did.
- The code generator writes the text again. A difference between what it writes and the source in meaning would show in the same tests.
- The first build of CI and of an install is longer by the build of about 100 crates.

## How it is tested

- Each scenario of the delta has a test of `cargo test`. That of "A build with such a script" runs the build script; `cargo build` was run once with `const = ;` in `reader.ts` on 2026-12-21, and ended with 101 and the path of the script.
- `cargo build` was run once more after a change of `reader.ts`, and the binary held the changed text.
- The scenarios of the specs `command`, `engine`, `materials` and `pictures` stay and pass.

## Scenario review

Searched: 8 requirements with 22 scenarios. The run returned 26 clauses, 5 of them not shown or shown in part, and 11 behaviors.

Ended: 2026-12-21T08:38:46Z

Cut:

- Requirement "The build takes the types out of a script": split. The refusal of a text that is no TypeScript went to a requirement of its own. Reason: two behaviors.
- Scenario "A build with such a script": written. Reason: the clause that the build ends with a status other than 0 had none.
- Scenario "A file of an ignored folder": written. Reason: the clause of the ignored folders was shown by the settings alone.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| JavaScript that holds no type, for the types inside a value | | Scenario "A type inside a value" |
| The files go into the folder that cargo gives the build script | | Scenario "The folder of the build" |
| The binary holds the text of the two scripts | | Scenario "The text in the binary" |
| The lint reads each TypeScript file outside the ignored folders | | Scenario "A file outside the folders of the scripts" |
| Each step of CI has the path | | Scenario "What a step may not hold" |
| A `package.json` stands at the root | The proposal: "no `package.json`" | Scenario "The files that git tracks" |
| The build starts `node` to take the types out | The proposal: "A build needs Rust alone, as now" | Scenario "The programs that the build starts" |
| A settings file in a folder of the scripts, or a line in a script, turns a rule off | The proposal: "no rule of the repository's own, and every finding is fixed" | Scenario "Another settings file or a line that turns a rule off" |
| The settings of the format hold one more option | The proposal: "with the settings of `code-checks` and no rule of the repository's own" | Scenario "The settings of the format" |
| The README names none of the checks | The proposal: "the README lists them" | Requirement "The README lists the checks of the scripts" |
| A changed script does not reach the binary at the next build | "A changed script reaches the next build", added to the proposal | Scenario "The files that cargo watches" |
| The build writes a script that the engine refuses before it runs, such as one that declares a name twice | "The build refuses a script that an engine would refuse before it runs", added to the proposal | Scenario "A name that is declared twice" |
| An option of `tsconfig.json` weakens `strict` | "no option of the type check is turned off", added to the proposal | Scenario "The settings of the type check" |
| A step of CI finds a fault and the job passes | "A finding fails the job", added to the proposal | Scenario "What a step may not hold" |

The last four had no sentence before the search. The sentences are part of the proposal that is put forward for approval.

Asked:

- none

Dropped:

- The built `reader.js` reads a style otherwise than the `reader.js` of today. The scenarios of the requirement "The materials hold how the elements differ" of the main spec `materials` hold what it reads of a style, a text, a field, a size and a place.

Not searched: the requirements "A changed script reaches the next build" and "The README lists the checks of the scripts", and each scenario of the table above.
