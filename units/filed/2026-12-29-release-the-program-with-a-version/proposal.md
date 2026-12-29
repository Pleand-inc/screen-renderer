# Proposal

## Why

`screen-renderer` has no release. Whoever uses it builds it from a commit, which needs Rust 1.100.1: a repository that takes it as a submodule builds it once in each checkout, and the README has a person build it with `cargo install`. In two runs of the check of this repository on 2026-12-29 the build of the program with its tests took 110 and 145 seconds. On one computer on that day, 18 built copies in the checkouts of repositories held 6.7 GB.

## What Changes

- **Each commit that reaches `main` is released under the version of `Cargo.toml`.** A workflow builds the program for the four systems for which the tool names an engine, and publishes the archives with a file of their checksums.
- **A pull request into `main` whose version is not higher than each released one fails its check**, so a forgotten version is found before the merge. A version is released once, and its files do not change.
- **The README says how the program is installed from a release**, before the way to build it.

What this does not do:

- It changes nothing of the program. `screen-renderer --version` prints the version and the commit as before.
- It moves no repository from the submodule to a release.
- It signs no archive with a certificate of Apple, and adds no command that updates the program.

## Impact

- The new spec `releases`.
- `.github/workflows/release.yml` is new, and `.github/workflows/check.yml` gets one step.
- `README.md`: the sections "Use" and "Working on it".
- After the merge into `main`, the release and its tag are public, and a copy that someone took of it stays.
