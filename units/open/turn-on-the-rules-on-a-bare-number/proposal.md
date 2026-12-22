# Proposal

## Why

The TypeScript of this repository declares a place in a list, a size in points of a page, an id of a process and a time in milliseconds as one type, `number`, so one that is given for another is not reported.

`code-checks` holds a frame that gives a number a kind, and two rules of the lint that ask for one: `no-bare-number`, which reports a declared type `number`, and `no-schema-of-a-bare-number`, which reports a schema of zod that reads a number without a kind. Both are off here. Run on this repository on 2026-12-22, they report 29 places in three files: 21 in `src/page/reader.ts`, 2 in `src/page/same_for_both_builds.ts` and 6 in `tests/screens/what-appears.ts`. All 29 are of the first rule.

## What Changes

- The submodule `code-checks` moves from deda311 to 24a7cb5, which holds the kinds of values and the two rules.
- `.oxlintrc.json` turns the two rules on.
- The three scripts are left out of `no-bare-number`, each by its name. A kind is made by a function of another module, the build hands each script on alone, and neither the engine nor `osascript` runs one that imports a module. The 29 places stay as they are.

What this gives up:

- Every TypeScript file of today that declares a number is left out of `no-bare-number`. The rule reports a file that is added later. The other rule holds in every file.

What this does not do:

- It changes no script, nothing of the build and nothing that the tool draws, reads or writes.
- It changes nothing of `code-checks`.

## Capabilities

- Modified: `checks-of-the-scripts`.

## Impact

- The submodule `code-checks`, `.oxlintrc.json`, and the tests of the settings and of the lint in `tests/scripts/settings.rs` and `tests/scripts/checks.rs`.
- A later TypeScript file in which one of the two rules finds something fails the job `check` of its pull request. A number that TypeScript infers is not reported.
- No file of the repository can import a kind yet: the type check refuses the import. A later script that has to declare a number is left out by its name as the three are, or comes with a build that joins the kinds into it.
