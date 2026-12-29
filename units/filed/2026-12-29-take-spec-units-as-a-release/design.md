# Design

## Context

- The submodule `spec-units` stands at `6ce6a5b`. The step "Build spec-units" of `.github/workflows/check.yml` builds it, and the last step of the job runs `spec-units/target/release/spec-units check`. `README.md` gives the same build and the same path. No spec of the repository says how its specs are checked.
- The release `v0.1.0` of `Pleand-inc/spec-units` holds one archive for each of four systems and `SHA256SUMS`. At `a87386f`, `code-checks` holds `scripts/released-tool.ts`, `scripts/run-a-released-tool.ts` and `scripts/write-a-released-tool.ts`, which state and test how a file `released-tools.json` is read, where a program is kept, and what a refused download does. This unit states none of that again.
- `.oxlintrc.json`, `.oxfmtrc.json` and the two lists `exclude` of `Cargo.toml` name `spec-units`. `tests/scripts/settings.rs` compares the first two with a list of its own, and `tests/scripts/support.rs` leaves `spec-units` out of the files that git tracks.
- The submodule `code-checks` stands at `a2bd113`. Between it and `a87386f`, `oxlintrc.json`, `oxfmtrc.json`, `lint/`, `values/` and the check of the workflows are the same, read from the difference of the two commits. The lint of Rust reports a function with more than three parameters also where a line of the code allows it. No Rust file of the repository holds an `allow` of a lint of Clippy; the lint was not run at `a87386f` before this design.
- `Cargo.toml` and `Cargo.lock` hold the version `0.1.0`, whose release is out. The files of `develop` are those of the tag `v0.1.0`. The spec `releases` has a pull request into `main` refused at a version that is released.
- The change touches the levels Code and Architecture of design.

## Decisions

### The repository names a release, and holds no submodule of the tool

- `released-tools.json` holds the entry `spec-units` at `0.1.0`, written by `write-a-released-tool.ts`. Its version and its four checksums are the pin, in place of the commit of the submodule.
- Reason: the built program then comes once for a computer, and a checkout and a run of the check build nothing for the specs.
- Rejected: keeping the submodule beside the entry. The commit of the one and the version of the other would be two answers to which tool the repository uses.
- `code-checks` moves to `a87386f` and stays a submodule. Reason: that commit holds the scripts, and the settings of the lint, the tests and the steps of the job read files of `code-checks` in the checkout.

### The step that checks the specs keeps its place

- The last step of the job `check` keeps its name, and its command becomes `node code-checks/scripts/run-a-released-tool.ts spec-units check`. The step "Build spec-units" goes, and so does `spec-units` in both lists `exclude` of `Cargo.toml`.
- Reason: the two lists kept cargo away from a package that this repository built. Nothing builds it now, and the folder that a checkout kept is a workspace of its own that git ignores.
- Rust stays on the runner, because it builds `screen-renderer`.

### The job gets no step for the tool

- The step that runs the command takes the program.
- Reason: a step that only downloads would be a second place that names the tool.
- The job runs on `ubuntu-24.04`. The program of the release for Linux needs the C library of Ubuntu 24.04 or a newer one, so the job stays on that system or a newer one. Node 26.15.0 and the packages of `code-checks` are there before the step, for the other checks.
- Cost: each run of the job downloads about 300 KB from GitHub, and a run fails when GitHub serves no release. The same run already fetches the repository and packages from the network.

### A folder that a checkout kept is left out, and not removed

- When a pull takes a submodule out, git leaves its folder in the checkout as files that it does not track. `.gitignore` gets `/spec-units/`, and `spec-units` stays in the `ignorePatterns` of `.oxlintrc.json` and of `.oxfmtrc.json`.
- Reason: a checkout or a worktree in which somebody works now holds that folder, and goes on working after it takes this change in. The check of comments and the lint of Rust read no file that git ignores, so the line of `.gitignore` answers for them.
- Rejected: a script that removes the folder, which would delete in a worktree in which somebody else works.
- Cost: the line and the two lists name a folder that the repository no longer holds. A checkout may remove its folder at any time.
- `tests/scripts/support.rs` stops leaving `spec-units` out of the files that git tracks. Reason: git tracks nothing there, and a file that came in under that name would otherwise pass the tests on JavaScript and on settings of the lint.

### This unit raises the version to `0.1.1`

- `version` of `Cargo.toml` and of the package in `Cargo.lock` becomes `0.1.1`.
- Reason: a pull request into `main` is refused at `0.1.0`, whose release is out. The number raises the last of the three, because no caller has to change anything.
- Rejected: leaving the number to a later change. The next pull request into `main` would fail until a commit that raises it follows.
- This is a one-way door. The merge into `develop` releases nothing. The merge of `develop` into `main` publishes the release `v0.1.1` with its tag, and a copy that someone took of it stays also when the change is reverted.
- The program of `v0.1.1` is that of `v0.1.0` but for what it says of itself: `--version` prints the new version and the new commit, and the materials name the new version as that of the tool. This holds as long as no other change reaches `main` with it.
- Cost: a release without a change for its users, and the four builds of its workflow.

### The ties of the lint requirement name it by its title

- Eight ties of `specs/checks-of-the-scripts/ties.json` name "The lint of the scripts takes the settings of `code-checks`" by the title that it had before, and one of them names a test by an earlier name. They get the title and the name of today.
- Reason: this unit changes that requirement and its test, and a tie that names neither leads to nothing.

## How it is shown

- Tests in `tests/scripts/` hold "The entry of the tool", the two scenarios on what git holds, the two on the step of the job, "What the section says", and the scenarios of `checks-of-the-scripts`, each with its tie.
- "The checksums of the release" and "The specs of the branch" need the release from GitHub. The first is run once by hand when the entry is written, and the second is the step of the job.

## Design levels

| Question | Decision | Scenario |
| --- | --- | --- |
| Is the responsibility of a function or module clear? | `code-checks` takes and starts the program. The repository names it and starts the script | "The step of the job" |
| Are external values kept apart from internal assumptions? | The program is compared with the checksum of the entry before it runs, by the script of `code-checks` | "The entry of the tool", "The checksums of the release" |
| Does each function's success also hold on the combined path? | The job runs the command itself, on a computer that has no program yet | "The specs of the branch" |
| Who owns each piece of data and each rule? | `released-tools.json` owns the version of the tool, `Cargo.toml` that of `screen-renderer`, and the repository of the tool its specs and its code | "The entry of the tool", "No submodule of the tool" |
| Do dependencies point in the intended direction? | The repository depends on a release of the tool and on `code-checks`. Nothing of it reads a file of the repository of the tool | "No submodule of the tool", "The step of the job" |
| What is compatible and what changed? | The specs are checked by the same command `check`. A checkout needs the network once for a computer in place of a build. A checkout that kept the folder works on | "A folder that a checkout kept", "What the section says" |
| How far does a partial failure reach? | A release that cannot be downloaded fails the one step that checks the specs, and none of the checks before it | "The step of the job", "What the step may not hold" |
| Does a later step put right, in silence, what the product itself sent unfinished? | No. A file without the entry and a failed download end the command with a status other than 0, and nothing hides it | "What the step may not hold" |

## Scenario review

One run searched 6 requirements with 17 scenarios. It returned 26 clauses, 5 of them not shown (each in part), and no behavior.

Ended: 2026-12-29T10:21:12Z

Cut:

- `checks-of-the-specs`: a new spec of four requirements, one behavior each: the entry of `released-tools.json`, what git holds of the tool, the step of the job `check`, and what the README gives as the way to start the tool.
- `checks-of-the-scripts`, "The scripts are TypeScript and the repository holds no JavaScript" and "The lint of the scripts takes the settings of `code-checks`": nothing was cut. Each loses the words `and spec-units/` in its sentence and in the WHEN of its scenario, and its scenarios stay under their names.
- Nothing was taken out.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The job `check` of `check.yml` runs the command at the root; a job `check` of another file, an `if` of the job and a `defaults` of the job or of the workflow passed | | "The step of the job" names `check.yml`; "What the step may not hold" reads the job and the workflow |
| The job fails when the command ends with a status other than 0; a `continue-on-error` of the job and a `shell` that drops the status passed | | "What the step may not hold", with the sentence of the requirement on what neither the step, its job nor the workflow holds |
| The README gives no command that builds the tool; `cargo install` of the tool passed | | "What the section says" |
| The README names `released-tools.json` as the place of the version; a text that only names the file passed | | "What the section says" |
| A folder `spec-units/` below the root, which a pattern without a slash would ignore. The run did not return it; the proposal wrote the pattern without the slash | "`.gitignore` gets `/spec-units/`", of this design | "A folder of that name below the root", with the sentence on the root alone |

Asked:

- none

Dropped:

- none

Left as the main spec holds it: `checks-of-the-scripts`, "The scripts are TypeScript and the repository holds no JavaScript": "The scripts are `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts`". Its scenario asks that the three are among the tracked files, so a fourth script passes. This unit changes neither that sentence nor that scenario, and adds none for it.

Not searched: the scenario and the two sentences that this section names as added.
