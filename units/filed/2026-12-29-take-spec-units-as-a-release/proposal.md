# Proposal

## Why

The repository holds `spec-units`, the tool that keeps its specs, as a git submodule and builds it with cargo: once in each checkout, and once in each run of the check on GitHub. The tool now has releases with the built program for macOS and Linux (`v0.1.0` on 2026-12-29), and `code-checks` holds the scripts that take the program of a named release once for a computer.

## What Changes

- **`released-tools.json` at the root names the version of `spec-units`**, with the checksums of its four archives. The repository holds no submodule `spec-units`.
- **The specs are checked with `node code-checks/scripts/run-a-released-tool.ts spec-units check`**, in the job `check` and on a computer. The step that builds the tool goes.
- **The README starts the tool with that script**, for the check of the specs and for a new unit.
- A checkout that kept the folder `spec-units/` from the time of the submodule goes on working: git, the lint and the format leave the folder out.
- The submodule `code-checks` moves from `a2bd113` to `a87386f`, which holds the scripts.
- **The version of `screen-renderer` becomes `0.1.1`**, because a pull request into `main` is refused at `0.1.0`, whose release is out.

What this does not do:

- It changes no call and no material of `screen-renderer`. The program tells the new version, and nothing else of it is another.
- It changes no command of `spec-units`.
- It does not take `code-checks` as a release: that stays a submodule.
- It opens no pull request for a newer version of the tool.

## Capabilities

### New Capabilities

- `checks-of-the-specs`: which version of `spec-units` the repository uses, that git holds nothing of the tool, which step of the job of CI checks the specs, and what the README says of it.

### Modified Capabilities

- `checks-of-the-scripts`: the two requirements that name `spec-units/` as a folder in which git tracks files.

## Impact

- `.gitmodules` and the entry of the submodule `spec-units`; `released-tools.json`, new; `.gitignore`, which gets the folder of the root as `/spec-units/`; the submodule `code-checks`.
- `.github/workflows/check.yml`, `README.md`, `Cargo.toml` and `Cargo.lock`.
- `tests/scripts/`, and the `ties.json` of the two specs.
- The first check of the specs on a computer, and each run of the job on GitHub, downloads about 300 KB from GitHub.
- The merge of `develop` into `main` that holds this change publishes the release `v0.1.1`, which cannot be taken back from those who took it.
