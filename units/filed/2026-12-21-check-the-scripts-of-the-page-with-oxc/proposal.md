# Proposal

## Why

The repository holds three scripts in JavaScript, and no check but the search for comments reads them: `src/page/reader.js` (636 lines) and `src/page/same_for_both_builds.js` (87 lines), which the binary holds and the engine runs in each page, and `tests/screens/what-appears.js` (25 lines), which a test gives to `osascript` on macOS. The Rust code is linted and formatted in CI, and these are not.

Read on 2026-12-21 with the settings of `code-checks` at deda311: Oxlint reports 525 findings in the three files, 517 of them of the rules `no-unsafe-*`, which report a value without a type. A JavaScript file gives those rules no type to read, so the findings go only when the scripts are TypeScript.

The engine and `osascript` run no TypeScript. Tried on the same day: the engine 159.0.8154.112 left a script with a type annotation unrun, and `osascript -l JavaScript` ended with a `SyntaxError` on one. So the types are taken out before a script reaches them.

## What Changes

- **The three scripts become TypeScript**, under the same names with `.ts`, and no `.js` file stays in the repository outside the submodules. What each script does stays as it is.
- **The build takes the types out.** `build.rs` reads each script, takes out its types with the crates of Oxc, and writes the JavaScript into the folder of the build. The binary holds that text, and the test gives that file to `osascript`. A build needs Rust alone, as now. A changed script reaches the next build. The build refuses a script that an engine would refuse before it runs.
- **The lint and the format of `code-checks` read the scripts**, with the settings of `code-checks` and no rule of the repository's own, and every finding is fixed. A type check reads them too, and no option of the type check is turned off.
- **CI runs the three checks** in the job `check`, and the README lists them. A finding fails the job.
- `code-checks` goes from a84b381 to deda311.

What this gives up:

- The crates that the lock file names go from 33 to 137, all of them for the build script. A first build and an install with `cargo install` build them. A first build without optimization of a trial program with these crates took 83 s on a machine of 10 cores that ran other work at the same time. A release build, which an install makes, was not measured with these crates. The body of the pull request gives the time of the job `check` before and after.
- The text that the engine runs is written by the code generator of Oxc and not by a person: its lines and its spaces differ from the source, so a place that the engine names in an error is a place of the built file.

What this does not do:

- It changes nothing that the tool draws, reads or writes. The specs `command`, `engine`, `materials` and `pictures` stay as they are.
- It adds no bundler, no `package.json` and no package of npm to the repository. The checks run with the packages that `code-checks` already installs.

## Capabilities

- New: `checks-of-the-scripts`.

## Impact

- `src/page/reader.ts`, `src/page/same_for_both_builds.ts`, `tests/screens/what-appears.ts` in place of the three `.js` files.
- `build.rs`, `Cargo.toml`, `Cargo.lock`, `src/page/mod.rs`, `tests/screens/engine.rs`.
- `.oxlintrc.json`, `.oxfmtrc.json`, `tsconfig.json` at the root.
- `.github/workflows/check.yml`, `README.md`, the submodule `code-checks`.
